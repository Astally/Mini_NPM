use crate::data_structures::stack::Stack;

#[derive(Debug)]
pub struct Queue<T> {
    incoming: Stack<T>,
    outgoing: Stack<T>,
}

impl<T> Queue<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn enqueue(&mut self, value: T) {
        self.incoming.push(value);
    }

    pub fn dequeue(&mut self) -> Option<T> {
        self.move_incoming_to_outgoing();
        self.outgoing.pop()
    }

    pub fn front(&mut self) -> Option<&T> {
        self.move_incoming_to_outgoing();
        self.outgoing.peek()
    }

    pub fn len(&self) -> usize {
        self.incoming.len() + self.outgoing.len()
    }

    pub fn is_empty(&self) -> bool {
        self.incoming.is_empty() && self.outgoing.is_empty()
    }

    fn move_incoming_to_outgoing(&mut self) {
        if self.outgoing.is_empty() {
            while let Some(value) = self.incoming.pop() {
                self.outgoing.push(value);
            }
        }
    }
}

impl<T> Default for Queue<T> {
    fn default() -> Self {
        Self {
            incoming: Stack::new(),
            outgoing: Stack::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_queue_is_empty() {
        let queue = Queue::<i32>::new();

        assert!(queue.is_empty());
        assert_eq!(queue.len(), 0);
    }

    #[test]
    fn enqueue_and_dequeue_follow_fifo_order() {
        let mut queue = Queue::new();

        queue.enqueue(10);
        queue.enqueue(20);
        queue.enqueue(30);

        assert_eq!(queue.dequeue(), Some(10));
        assert_eq!(queue.dequeue(), Some(20));
        assert_eq!(queue.dequeue(), Some(30));
        assert_eq!(queue.dequeue(), None);
    }

    #[test]
    fn front_returns_first_element_without_removing_it() {
        let mut queue = Queue::new();

        queue.enqueue(10);
        queue.enqueue(20);

        assert_eq!(queue.front(), Some(&10));
        assert_eq!(queue.len(), 2);
        assert_eq!(queue.dequeue(), Some(10));
    }

    #[test]
    fn preserves_order_when_enqueueing_after_dequeue() {
        let mut queue = Queue::new();

        queue.enqueue(10);
        queue.enqueue(20);

        assert_eq!(queue.dequeue(), Some(10));

        queue.enqueue(30);

        assert_eq!(queue.dequeue(), Some(20));
        assert_eq!(queue.dequeue(), Some(30));
    }

    #[test]
    fn queue_supports_string_values() {
        let mut queue = Queue::new();

        queue.enqueue(String::from("first"));
        queue.enqueue(String::from("second"));

        assert_eq!(queue.dequeue().as_deref(), Some("first"));
        assert_eq!(queue.dequeue().as_deref(), Some("second"));
    }
}
