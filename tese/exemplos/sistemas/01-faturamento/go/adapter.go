package main

type Adapter struct {
	clock  string
	events []Event
}

func NewAdapter() *Adapter {
	return &Adapter{clock: FixedClock, events: []Event{}}
}

func (a *Adapter) NewID() string          { return FixedID }
func (a *Adapter) Publish(e Event)        { a.events = append(a.events, e) }
func (a *Adapter) Recorded() []Event      { return append([]Event(nil), a.events...) }
