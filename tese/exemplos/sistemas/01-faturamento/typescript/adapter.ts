
import { FIXED_CLOCK, FIXED_ID, type Event } from './contract.ts';

export class Adapter {
  readonly clock: string = FIXED_CLOCK;
  private events: Event[] = [];

  newId(): string { return FIXED_ID; }
  publish(event: Event): void { this.events.push(event); }
  recorded(): Event[] { return [...this.events]; }
}
