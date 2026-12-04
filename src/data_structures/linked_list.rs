#[derive(Debug)]
struct Node<T> {
    value: T,
    next: Option<Box<Node<T>>>,
}

#[derive(Debug)]
pub struct LinkedList<T> {
    head: Option<Box<Node<T>>>,
    len: usize,
}

pub struct LinkedListIter<'a, T> {
    next: Option<&'a Node<T>>,
}

impl<T> LinkedList<T> {
    pub fn new() -> Self {
        Self { head: None, len: 0 }
    }

    pub fn push_front(&mut self, value: T) {
        let new_node = Box::new(Node {
            value,
            next: self.head.take(),
        });

        self.head = Some(new_node);
        self.len += 1;
    }

    pub fn pop_front(&mut self) -> Option<T> {
        let head = self.head.take()?;

        self.head = head.next;
        self.len -= 1;

        Some(head.value)
    }

    pub fn front(&self) -> Option<&T> {
        self.head.as_deref().map(|node| &node.value)
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn is_empty(&self) -> bool {
        self.len == 0
    }

    pub fn iter(&self) -> LinkedListIter<'_, T> {
        LinkedListIter {
            next: self.head.as_deref(),
        }
    }
}

impl<T> Default for LinkedList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<'a, T> Iterator for LinkedListIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        let node = self.next?;

        self.next = node.next.as_deref();

        Some(&node.value)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new_list_is_empty() {
        let list = LinkedList::<i32>::new();

        assert!(list.is_empty());
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn push_front_inserts_values_at_the_beginning() {
        let mut list = LinkedList::new();

        list.push_front(10);
        list.push_front(20);
        list.push_front(30);

        assert_eq!(list.len(), 3);
        assert_eq!(list.iter().copied().collect::<Vec<_>>(), vec![30, 20, 10]);
    }

    #[test]
    fn pop_front_removes_and_returns_the_first_value() {
        let mut list = LinkedList::new();

        list.push_front(10);
        list.push_front(20);

        assert_eq!(list.pop_front(), Some(20));
        assert_eq!(list.len(), 1);
        assert_eq!(list.pop_front(), Some(10));
        assert!(list.is_empty());
    }

    #[test]
    fn pop_front_on_empty_list_returns_none() {
        let mut list = LinkedList::<i32>::new();

        assert_eq!(list.pop_front(), None);
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn iterator_visits_values_from_first_to_last() {
        let mut list = LinkedList::new();

        list.push_front(10);
        list.push_front(20);
        list.push_front(30);

        let values = list.iter().copied().collect::<Vec<_>>();

        assert_eq!(values, vec![30, 20, 10]);
    }

    #[test]
    fn linked_list_supports_string_values() {
        let mut list = LinkedList::new();

        list.push_front(String::from("first"));
        list.push_front(String::from("second"));

        assert_eq!(
            list.iter().map(String::as_str).collect::<Vec<_>>(),
            vec!["second", "first"]
        );
    }
}
