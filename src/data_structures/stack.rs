use crate::data_structures::linked_list::LinkedList;

#[derive(Debug)]
pub struct Stack<T> {
    items: LinkedList<T>,
}

impl<T> Stack<T> {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn push(&mut self, value: T) {
        self.items.push_front(value);
    }

    pub fn pop(&mut self) -> Option<T> {
        self.items.pop_front()
    }

    pub fn peek(&self) -> Option<&T> {
        self.items.front()
    }

    pub fn len(&self) -> usize {
        self.items.len()
    }

    pub fn is_empty(&self) -> bool {
        self.items.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = &T> {
        self.items.iter()
    }
}

impl<T> Default for Stack<T> {
    fn default() -> Self {
        Self {
            items: LinkedList::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_stack_is_empty() {
        let stack = Stack::<i32>::new();

        assert!(stack.is_empty());
        assert_eq!(stack.len(), 0);
    }

    #[test]
    fn push_and_pop_follow_lifo_order() {
        let mut stack = Stack::new();

        stack.push(10);
        stack.push(20);
        stack.push(30);

        assert_eq!(stack.pop(), Some(30));
        assert_eq!(stack.pop(), Some(20));
        assert_eq!(stack.pop(), Some(10));
        assert_eq!(stack.pop(), None);
    }

    #[test]
    fn peek_returns_top_without_removing_it() {
        let mut stack = Stack::new();

        stack.push(10);
        stack.push(20);

        assert_eq!(stack.peek(), Some(&20));
        assert_eq!(stack.len(), 2);
        assert_eq!(stack.pop(), Some(20));
    }

    #[test]
    fn iterator_visits_values_from_top_to_bottom() {
        let mut stack = Stack::new();

        stack.push(10);
        stack.push(20);
        stack.push(30);

        assert_eq!(stack.iter().copied().collect::<Vec<_>>(), vec![30, 20, 10]);
    }

    #[test]
    fn stack_supports_string_values() {
        let mut stack = Stack::new();

        stack.push(String::from("first"));
        stack.push(String::from("second"));

        assert_eq!(
            stack.iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["second", "first"]
        );
    }
}
