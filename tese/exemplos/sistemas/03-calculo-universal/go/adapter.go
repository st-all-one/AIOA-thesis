package main

type injectedPorts struct{}

func (injectedPorts) Now() string        { return "fixed" }
func (injectedPorts) NewID() string      { return "fixed" }
func (injectedPorts) Emit(_event string) {}

var Ports Port = injectedPorts{}
