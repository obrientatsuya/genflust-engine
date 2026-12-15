//! Barramento de observação (ENGINE_VISION2 §3.9): envelopes imutáveis com
//! tick/sequência, assinantes com fila limitada e política de consumidor lento
//! (descarta o mais antigo e conta). A simulação nunca lê as filas (R9).

use std::collections::VecDeque;

use api::{EngineError, EventSink, Value};

/// Evento de observação já carimbado.
#[derive(Debug, Clone, PartialEq)]
pub struct Event {
    pub kind: String,
    pub tick: u64,
    pub origin: String,
    pub sequence: u64,
    pub payload: Value,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct SubscriptionId(u64);

impl SubscriptionId {
    pub fn raw(self) -> u64 {
        self.0
    }
}

struct Subscriber {
    id: SubscriptionId,
    queue: VecDeque<Event>,
    dropped: u64,
}

/// Barramento com histórico por assinante; evento é entregue a todos na ordem
/// de emissão. Fila cheia descarta o evento mais antigo (nunca bloqueia).
pub struct EventBus {
    tick: u64,
    next_sequence: u64,
    next_subscription: u64,
    max_queue: usize,
    subscribers: Vec<Subscriber>,
}

impl Default for EventBus {
    fn default() -> Self {
        Self::new(256)
    }
}

impl EventBus {
    pub fn new(max_queue: usize) -> Self {
        Self {
            tick: 0,
            next_sequence: 0,
            next_subscription: 0,
            max_queue: max_queue.max(1),
            subscribers: Vec::new(),
        }
    }

    pub fn set_tick(&mut self, tick: u64) {
        self.tick = tick;
    }

    pub fn tick(&self) -> u64 {
        self.tick
    }

    pub fn subscribe(&mut self) -> SubscriptionId {
        let id = SubscriptionId(self.next_subscription);
        self.next_subscription += 1;
        self.subscribers.push(Subscriber {
            id,
            queue: VecDeque::with_capacity(self.max_queue.min(64)),
            dropped: 0,
        });
        id
    }

    pub fn unsubscribe(&mut self, id: SubscriptionId) -> bool {
        let before = self.subscribers.len();
        self.subscribers.retain(|s| s.id != id);
        self.subscribers.len() != before
    }

    /// Remove e devolve os eventos pendentes do assinante, em ordem.
    pub fn drain(&mut self, id: SubscriptionId) -> Vec<Event> {
        self.subscribers
            .iter_mut()
            .find(|s| s.id == id)
            .map(|s| s.queue.drain(..).collect())
            .unwrap_or_default()
    }

    pub fn dropped(&self, id: SubscriptionId) -> u64 {
        self.subscribers
            .iter()
            .find(|s| s.id == id)
            .map(|s| s.dropped)
            .unwrap_or(0)
    }

    pub fn has_subscribers(&self) -> bool {
        !self.subscribers.is_empty()
    }

    pub fn subscriber_count(&self) -> usize {
        self.subscribers.len()
    }

    /// Carimba e publica; devolve a sequência do evento.
    pub fn publish(&mut self, kind: &str, origin: &str, payload: Value) -> u64 {
        let sequence = self.next_sequence;
        self.next_sequence += 1;
        if self.subscribers.is_empty() {
            return sequence;
        }
        let event = Event {
            kind: kind.to_string(),
            tick: self.tick,
            origin: origin.to_string(),
            sequence,
            payload,
        };
        for subscriber in &mut self.subscribers {
            if subscriber.queue.len() == self.max_queue {
                subscriber.queue.pop_front();
                subscriber.dropped += 1;
            }
            subscriber.queue.push_back(event.clone());
        }
        sequence
    }
}

impl EventSink for EventBus {
    fn emit(&mut self, kind: &str, payload: Value) -> Result<(), EngineError> {
        self.publish(kind, "engine", payload);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::EventBus;
    use api::{EventSink, Value};

    #[test]
    fn stamps_tick_and_sequence_in_order() {
        let mut bus = EventBus::new(8);
        let sub = bus.subscribe();
        bus.set_tick(7);
        bus.publish("a", "engine", Value::s("one"));
        bus.set_tick(8);
        bus.publish("b", "scene", Value::s("two"));
        let events = bus.drain(sub);
        assert_eq!(events.len(), 2);
        assert_eq!((events[0].tick, events[0].sequence), (7, 0));
        assert_eq!((events[1].tick, events[1].sequence), (8, 1));
        assert_eq!(events[0].kind, "a");
        assert_eq!(events[1].origin, "scene");
    }

    #[test]
    fn delivers_a_copy_to_each_subscriber() {
        let mut bus = EventBus::new(8);
        let a = bus.subscribe();
        let b = bus.subscribe();
        bus.publish("x", "engine", Value::s("payload"));
        assert_eq!(bus.drain(a).len(), 1);
        assert_eq!(bus.drain(b).len(), 1);
        assert!(bus.drain(a).is_empty());
    }

    #[test]
    fn slow_consumer_drops_oldest_and_counts() {
        let mut bus = EventBus::new(2);
        let sub = bus.subscribe();
        for i in 0..3 {
            bus.publish("x", "engine", Value::i(i));
        }
        let events = bus.drain(sub);
        assert_eq!(events.len(), 2);
        assert_eq!(events[0].sequence, 1, "o mais antigo foi descartado");
        assert_eq!(events[1].sequence, 2);
        assert_eq!(bus.dropped(sub), 1);
    }

    #[test]
    fn unsubscribe_stops_delivery() {
        let mut bus = EventBus::new(8);
        let sub = bus.subscribe();
        assert!(bus.unsubscribe(sub));
        assert!(!bus.has_subscribers());
        assert!(bus.drain(sub).is_empty());
        assert!(!bus.unsubscribe(sub));
    }

    #[test]
    fn event_sink_uses_engine_origin() {
        let mut bus = EventBus::new(8);
        let sub = bus.subscribe();
        bus.emit("state_changed", Value::s("x")).unwrap();
        let events = bus.drain(sub);
        assert_eq!(events[0].origin, "engine");
        assert_eq!(events[0].kind, "state_changed");
    }
}
