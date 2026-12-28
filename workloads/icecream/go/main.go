// Soft Serve protocol 1. The harness validates the scenario before invoking this worker.
package main

import (
	"container/heap"
	"encoding/json"
	"fmt"
	"os"
	"slices"
)

type scenario struct {
	Version  uint64  `json:"version"`
	Name     string  `json:"name"`
	Drones   uint64  `json:"drones"`
	Timeout  uint64  `json:"timeout_ms"`
	Attempts uint64  `json:"max_attempts"`
	Until    uint64  `json:"until_ms"`
	Limit    uint64  `json:"max_events"`
	Events   []event `json:"events"`
}

type event struct {
	At    uint64 `json:"at_ms"`
	Kind  string `json:"kind"`
	ID    uint64 `json:"id"`
	Value uint64 `json:"value"`
}

type record struct {
	Event   event  `json:"event"`
	Outcome string `json:"outcome"`
}

type history struct {
	Trace       []record `json:"trace"`
	Termination string   `json:"termination"`
	Final       uint64   `json:"final_ms"`
	Wait        []uint64 `json:"wait_ranks"`
	Latency     []uint64 `json:"latency_ranks"`
}

var priority = map[string]int{"fail": 0, "complete": 1, "timeout": 2, "submit": 3, "cancel": 4, "recover": 5}

type entry struct {
	event
	sequence int
}
type calendar []entry

func (c calendar) Len() int { return len(c) }
func (c calendar) Less(i, j int) bool {
	a, b := c[i], c[j]
	if a.At != b.At {
		return a.At < b.At
	}
	if a.Kind != b.Kind {
		return priority[a.Kind] < priority[b.Kind]
	}
	return a.sequence < b.sequence
}
func (c calendar) Swap(i, j int) { c[i], c[j] = c[j], c[i] }
func (c *calendar) Push(x any)   { *c = append(*c, x.(entry)) }
func (c *calendar) Pop() any {
	n := len(*c) - 1
	x := (*c)[n]
	*c = (*c)[:n]
	return x
}

type order struct {
	id, accepted, duration, attempts uint64
	waiting                          bool
}
type drone struct {
	generation uint64
	offline    bool
	active     *order
}
type fleet struct {
	drones           []drone
	byID             map[uint64]*order
	accepted         []*order
	waits, latencies []uint64
}

func (f *fleet) apply(e event, maxAttempts uint64) string {
	switch e.Kind {
	case "submit":
		if o := f.byID[e.ID]; o != nil {
			if e.Value == o.duration {
				return "duplicate"
			}
			return "conflict"
		}
		o := &order{id: e.ID, accepted: e.At, duration: e.Value, waiting: true}
		f.byID[e.ID] = o
		f.accepted = append(f.accepted, o)
		return "accepted"
	case "cancel":
		if o := f.byID[e.ID]; o != nil && o.waiting {
			o.waiting = false
			return "cancelled"
		}
		return "ignored"
	}
	d := &f.drones[e.ID-1]
	switch e.Kind {
	case "recover":
		if !d.offline {
			return "ignored"
		}
		d.offline = false
		return "idle"
	case "fail":
		if d.offline {
			return "ignored"
		}
		d.offline = true
		if d.active == nil {
			return "offline"
		}
	case "complete", "timeout":
		if d.active == nil || e.Value != d.generation {
			return "stale"
		}
	}
	o := d.active
	d.active = nil
	if e.Kind == "complete" {
		f.latencies = append(f.latencies, e.At-o.accepted)
		return "delivered"
	}
	if o.attempts == maxAttempts {
		return "failed"
	}
	o.waiting = true
	return "retry"
}

func ranks(samples []uint64) []uint64 {
	n := len(samples)
	if n == 0 {
		return []uint64{}
	}
	slices.Sort(samples)
	return []uint64{samples[(50*n-1)/100], samples[(95*n-1)/100], samples[(99*n-1)/100]}
}

func schedule(s scenario) history {
	f := fleet{drones: make([]drone, s.Drones), byID: make(map[uint64]*order)}
	h := history{Trace: []record{}, Termination: "exhausted"}
	var queue calendar
	serial := 0
	add := func(e event) { heap.Push(&queue, entry{e, serial}); serial++ }
	for _, e := range s.Events {
		add(e)
	}
	for count := uint64(0); len(queue) > 0; count++ {
		if queue[0].At > s.Until {
			h.Final = s.Until
			h.Termination = "until"
			break
		}
		if count == s.Limit {
			h.Termination = "event_limit"
			break
		}
		e := heap.Pop(&queue).(entry).event
		h.Final = e.At
		h.Trace = append(h.Trace, record{e, f.apply(e, s.Attempts)})
		if len(queue) > 0 && queue[0].At == e.At {
			continue
		}

		// Scan in original acceptance order. A retry keeps its place.
		next := 0
		for i := range f.drones {
			d := &f.drones[i]
			if d.offline || d.active != nil {
				continue
			}
			for next < len(f.accepted) && !f.accepted[next].waiting {
				next++
			}
			if next == len(f.accepted) {
				break
			}
			o := f.accepted[next]
			o.waiting = false
			if o.attempts == 0 {
				f.waits = append(f.waits, e.At-o.accepted)
			}
			o.attempts++
			d.generation++
			d.active = o
			id := uint64(i + 1)
			h.Trace = append(h.Trace, record{event{e.At, "dispatch", o.id, id}, "dispatched"})
			add(event{e.At + o.duration, "complete", id, d.generation})
			add(event{e.At + s.Timeout, "timeout", id, d.generation})
		}
	}
	if len(queue) == 0 {
		for _, o := range f.accepted {
			if o.waiting {
				h.Termination = "stalled"
				break
			}
		}
	}
	h.Wait = ranks(f.waits)
	h.Latency = ranks(f.latencies)
	return h
}

func run() error {
	if len(os.Args) != 2 {
		return fmt.Errorf("expected one scenario path")
	}
	data, err := os.ReadFile(os.Args[1])
	if err != nil {
		return err
	}
	var s scenario
	if err = json.Unmarshal(data, &s); err != nil {
		return err
	}
	if s.Version != 1 || s.Drones > 64 || s.Timeout < 1 || s.Timeout > 1000000 || s.Attempts < 1 || s.Attempts > 8 || s.Until > 34000000000 || s.Limit < 1 || s.Limit > 100000 || len(s.Events) > 2000 {
		return fmt.Errorf("invalid scenario bounds")
	}
	for i, e := range s.Events {
		valid := e.At <= 1000000000 && e.ID > 0 && e.ID <= 1000000
		switch e.Kind {
		case "submit":
			valid = valid && e.Value > 0 && e.Value <= 1000000
		case "cancel":
			valid = valid && e.Value == 0
		case "fail", "recover":
			valid = valid && e.ID <= s.Drones && e.Value == 0
		case "complete":
			valid = valid && e.ID <= s.Drones && e.Value > 0 && e.Value <= 16000
		default:
			valid = false
		}
		if !valid {
			return fmt.Errorf("invalid event %d", i)
		}
	}
	return json.NewEncoder(os.Stdout).Encode(schedule(s))
}

func main() {
	if err := run(); err != nil {
		fmt.Fprintln(os.Stderr, err)
		os.Exit(1)
	}
}
