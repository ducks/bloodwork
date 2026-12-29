// Protocol 1. The CLI validates inputs before starting this process.
const std = @import("std");
const Allocator = std.mem.Allocator;
const Kind = enum { fail, complete, timeout, submit, cancel, recover, dispatch };
const Outcome = enum {
    accepted,
    duplicate,
    conflict,
    cancelled,
    ignored,
    idle,
    stale,
    delivered,
    failed,
    retry,
    offline,
    dispatched,
};
const Event = struct {
    at_ms: u64,
    kind: Kind,
    id: u64,
    value: u64,
};
const Scenario = struct {
    version: u64 = 1,
    name: []const u8 = "test",
    drones: usize = 1,
    max_attempts: u64 = 2,
    timeout_ms: u64 = 5,
    until_ms: u64 = 50,
    max_events: usize = 100,
    events: []const Event,
};
const Record = struct { event: Event, outcome: Outcome };
const History = struct {
    trace: []const Record,
    final_ms: u64,
    termination: enum { until, exhausted, stalled, event_limit },
    wait_ranks: []const u64,
    latency_ranks: []const u64,
};

test "failure beats completion and generation one timeout is stale" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const h = try schedule(arena.allocator(), .{ .events = &.{
        event(0, .submit, 8, 3), event(3, .recover, 1, 0), event(3, .fail, 1, 0),
    } });
    const expected = [_]Outcome{ .accepted, .dispatched, .retry, .stale, .idle, .dispatched, .stale, .delivered, .stale };
    try std.testing.expectEqual(expected.len, h.trace.len);
    for (expected, h.trace) |outcome, row| try std.testing.expectEqual(outcome, row.outcome);
    try std.testing.expectEqualSlices(u64, &.{ 6, 6, 6 }, h.latency_ranks);
}

test "completion wins the deadline tie" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    const h = try schedule(arena.allocator(), .{ .until_ms = 5, .events = &.{event(0, .submit, 8, 5)} });
    try std.testing.expectEqual(Outcome.delivered, h.trace[2].outcome);
    try std.testing.expectEqual(Outcome.stale, h.trace[3].outcome);
}

test "limit mid batch and after a completed batch" {
    var arena = std.heap.ArenaAllocator.init(std.testing.allocator);
    defer arena.deinit();
    var s = Scenario{ .max_events = 1, .events = &.{ event(0, .submit, 9, 1), event(0, .submit, 1, 2) } };
    const a = try schedule(arena.allocator(), s);
    try std.testing.expect(a.termination == .event_limit and a.trace.len == 1);
    s.max_events = 2;
    const b = try schedule(arena.allocator(), s);
    try std.testing.expectEqual(event(0, .dispatch, 9, 1), b.trace[2].event);
}

fn event(at: u64, kind: Kind, id: u64, value: u64) Event {
    return .{ .at_ms = at, .kind = kind, .id = id, .value = value };
}

const Entry = struct {
    e: Event,
    serial: usize,
    fn compare(_: void, a: Entry, b: Entry) std.math.Order {
        if (a.e.at_ms != b.e.at_ms) return std.math.order(a.e.at_ms, b.e.at_ms);
        if (a.e.kind != b.e.kind) return std.math.order(@backingInt(a.e.kind), @backingInt(b.e.kind));
        return std.math.order(a.serial, b.serial);
    }
};
const Calendar = std.PriorityQueue(Entry, void, Entry.compare);
const Drone = struct { active: ?usize = null, generation: u64 = 0, offline: bool = false };
const Order = struct { id: u64, accepted: u64, duration: u64, attempts: u64 = 0 };
const State = struct {
    drones: []Drone,
    orders: []Order,
    positions: std.AutoHashMapUnmanaged(u64, usize) = .empty,
    // Bits are acceptance positions. Retrying restores the original position.
    waiting: std.StaticBitSet(2000) = .empty,
    waits: std.ArrayList(u64) = .empty,
    latencies: std.ArrayList(u64) = .empty,

    fn apply(self: *State, alloc: Allocator, e: Event, max_attempts: u64) !Outcome {
        switch (e.kind) {
            .submit => {
                if (self.positions.get(e.id)) |i| return if (self.orders[i].duration == e.value) .duplicate else .conflict;
                const pos = self.positions.count();
                try self.positions.put(alloc, e.id, pos);
                self.orders[pos] = .{ .id = e.id, .accepted = e.at_ms, .duration = e.value };
                self.waiting.set(pos);
                return .accepted;
            },
            .cancel => {
                const pos = self.positions.get(e.id) orelse return .ignored;
                if (!self.waiting.isSet(pos)) return .ignored;
                self.waiting.unset(pos);
                return .cancelled;
            },
            .dispatch => return error.InvalidEvent,
            else => {},
        }
        if (e.id == 0 or e.id > self.drones.len) return error.InvalidDrone;
        const d = &self.drones[@intCast(e.id - 1)];
        switch (e.kind) {
            .recover => {
                if (!d.offline) return .ignored;
                d.offline = false;
                return .idle;
            },
            .fail => {
                if (d.offline) return .ignored;
                d.offline = true;
                if (d.active == null) return .offline;
            },
            .timeout, .complete => if (d.active == null or d.generation != e.value) return .stale,
            else => unreachable,
        }
        const pos = d.active.?;
        const order = self.orders[pos];
        d.active = null;
        if (e.kind == .complete) {
            try self.latencies.append(alloc, e.at_ms - order.accepted);
            return .delivered;
        }
        if (order.attempts == max_attempts) return .failed;
        self.waiting.set(pos);
        return .retry;
    }
};

fn ranks(alloc: Allocator, samples: []u64) ![]const u64 {
    if (samples.len == 0) return &.{};
    std.mem.sort(u64, samples, {}, std.sort.asc(u64));
    const result = try alloc.alloc(u64, 3);
    for ([_]usize{ 50, 95, 99 }, result) |p, *r| r.* = samples[(p * samples.len - 1) / 100];
    return result;
}

fn schedule(alloc: Allocator, s: Scenario) !History {
    if (s.events.len > 2000 or s.drones > 64) return error.InvalidSize;
    var state = State{ .drones = try alloc.alloc(Drone, s.drones), .orders = try alloc.alloc(Order, s.events.len) };
    @memset(state.drones, .{});
    var trace: std.ArrayList(Record) = .empty;
    var queue: Calendar = .empty;
    for (s.events, 0..) |e, i| try queue.push(alloc, .{ .e = e, .serial = i });
    var serial = s.events.len;
    var popped: usize = 0;
    var now: u64 = 0;
    const reason: @FieldType(History, "termination") = while (queue.peek()) |next| {
        if (next.e.at_ms > s.until_ms) {
            now = s.until_ms;
            break .until;
        }
        if (popped == s.max_events) break .event_limit;
        const e = queue.pop().?.e;
        popped += 1;
        now = e.at_ms;
        const outcome = try state.apply(alloc, e, s.max_attempts);
        try trace.append(alloc, .{ .event = e, .outcome = outcome });
        if (queue.peek()) |head| {
            if (head.e.at_ms == now) continue;
        }
        for (state.drones, 1..) |*d, id| {
            if (d.offline or d.active != null) continue;
            const pos = state.waiting.findFirstSet() orelse break;
            state.waiting.unset(pos);
            const job = &state.orders[pos];
            if (job.attempts == 0) try state.waits.append(alloc, now - job.accepted);
            job.attempts += 1;
            d.generation += 1;
            d.active = pos;
            try trace.append(alloc, .{ .event = event(now, .dispatch, job.id, id), .outcome = .dispatched });
            try queue.push(alloc, .{ .e = event(now + job.duration, .complete, id, d.generation), .serial = serial });
            try queue.push(alloc, .{ .e = event(now + s.timeout_ms, .timeout, id, d.generation), .serial = serial + 1 });
            serial += 2;
        }
    } else if (state.waiting.findFirstSet() != null) .stalled else .exhausted;
    return .{ .trace = trace.items, .final_ms = now, .termination = reason, .wait_ranks = try ranks(alloc, state.waits.items), .latency_ranks = try ranks(alloc, state.latencies.items) };
}

pub fn main(init: std.process.Init) !void {
    const arena = init.arena.allocator();
    const args = try init.minimal.args.toSlice(arena);
    if (args.len != 2) return error.ExpectedScenarioPath;
    const bytes = try std.Io.Dir.cwd().readFileAlloc(init.io, args[1], arena, .unlimited);
    const s = try std.json.parseFromSliceLeaky(Scenario, arena, bytes, .{});
    const result = try schedule(arena, s);
    const json = try std.json.Stringify.valueAlloc(arena, result, .{});
    try std.Io.File.stdout().writeStreamingAll(init.io, json);
}
