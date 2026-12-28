package main

import (
	"slices"
	"testing"
)

func TestStaleGeneration(t *testing.T) {
	s := scenario{Drones: 1, Timeout: 5, Attempts: 2, Until: 20, Limit: 100,
		Events: []event{{0, "submit", 8, 3}, {3, "recover", 1, 0}, {3, "fail", 1, 0}}}
	h := schedule(s)
	var outcomes []string
	for _, r := range h.Trace {
		outcomes = append(outcomes, r.Outcome)
	}
	// The original completion loses the tie. Its timeout cannot end generation two.
	want := []string{"accepted", "dispatched", "retry", "stale", "idle", "dispatched", "stale", "delivered", "stale"}
	if !slices.Equal(outcomes, want) || h.Final != 8 || !slices.Equal(h.Latency, []uint64{6, 6, 6}) {
		t.Fatal(h)
	}
}

func TestDeadline(t *testing.T) {
	s := scenario{Drones: 1, Timeout: 5, Attempts: 1, Until: 5, Limit: 3, Events: []event{{0, "submit", 1, 5}}}
	h := schedule(s)
	if h.Termination != "exhausted" || len(h.Trace) != 4 || h.Trace[2].Outcome != "delivered" || h.Trace[3].Outcome != "stale" {
		t.Fatal(h)
	}
}

func TestLimit(t *testing.T) {
	s := scenario{Drones: 1, Timeout: 2, Attempts: 1, Until: 9, Limit: 1, Events: []event{{0, "submit", 8, 1}, {0, "submit", 1, 2}}}
	h := schedule(s)
	if h.Termination != "event_limit" || len(h.Trace) != 1 || h.Trace[0].Event.ID != 8 {
		t.Fatal(h)
	}
	s.Limit = 2
	h = schedule(s)
	if len(h.Trace) != 3 || h.Trace[2].Event != (event{0, "dispatch", 8, 1}) {
		t.Fatal(h)
	}
}

func TestNearestRanks(t *testing.T) {
	var samples []uint64
	for i := uint64(100); i > 0; i-- {
		samples = append(samples, i)
	}
	if got := ranks(samples); !slices.Equal(got, []uint64{50, 95, 99}) {
		t.Fatal(got)
	}
	if got := ranks(nil); got == nil || len(got) != 0 {
		t.Fatal("empty ranks must encode as []")
	}
}
