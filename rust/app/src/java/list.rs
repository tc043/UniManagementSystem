//! The original `adt` package: `DoublyLinkedList` and `LinkedQueue`.
//!
//! These are ported node for node (see DECISIONS D-6).

use std::cell::{Cell, RefCell};
use std::collections::VecDeque;
use std::rc::Rc;

/// What the lists need from an element: Java's `equals`, `toString` and,
/// for sorting, `compareTo`.
pub trait JObj: Clone {
    /// `this.equals(other)`.
    fn jeq(&self, other: &Self) -> bool;
    /// `String.valueOf(this)`.
    fn jstr(&self) -> String;
    /// `((Comparable) this).compareTo(other)`.
    fn jcmp(&self, _other: &Self) -> i32 {
        super::crash("java.lang.ClassCastException: element is not Comparable")
    }
}

impl JObj for String {
    fn jeq(&self, other: &Self) -> bool {
        self == other
    }
    fn jstr(&self) -> String {
        self.clone()
    }
    fn jcmp(&self, other: &Self) -> i32 {
        // String.compareTo: first differing UTF-16 unit, else length.
        let a: Vec<u16> = self.encode_utf16().collect();
        let b: Vec<u16> = other.encode_utf16().collect();
        for (x, y) in a.iter().zip(b.iter()) {
            if x != y {
                return i32::from(*x) - i32::from(*y);
            }
        }
        i32::try_from(a.len()).unwrap_or(0) - i32::try_from(b.len()).unwrap_or(0)
    }
}

impl JObj for i32 {
    fn jeq(&self, other: &Self) -> bool {
        self == other
    }
    fn jstr(&self) -> String {
        self.to_string()
    }
    fn jcmp(&self, other: &Self) -> i32 {
        match self.cmp(other) {
            std::cmp::Ordering::Less => -1,
            std::cmp::Ordering::Equal => 0,
            std::cmp::Ordering::Greater => 1,
        }
    }
}

impl JObj for f64 {
    fn jeq(&self, other: &Self) -> bool {
        // Double.equals compares bit patterns.
        self.to_bits() == other.to_bits()
    }
    fn jstr(&self) -> String {
        super::num::double_to_string(*self)
    }
}

/// A nullable element (`null` stored in a list).
impl<T: JObj> JObj for Option<T> {
    fn jeq(&self, other: &Self) -> bool {
        match (self, other) {
            (Some(a), Some(b)) => a.jeq(b),
            (Some(_), None) => false,
            (None, _) => super::npe(
                "Cannot invoke \"Object.equals(Object)\" because \"current.data\" is null",
            ),
        }
    }
    fn jstr(&self) -> String {
        match self {
            Some(v) => v.jstr(),
            None => "null".to_string(),
        }
    }
    fn jcmp(&self, other: &Self) -> i32 {
        match (self, other) {
            (Some(a), Some(b)) => a.jcmp(b),
            _ => super::npe("Cannot invoke \"java.lang.Comparable.compareTo(Object)\" because \"left.data\" is null"),
        }
    }
}

type Link = Option<usize>;

struct Node<T> {
    data: T,
    prev: Link,
    next: Link,
}

struct Inner<T> {
    nodes: Vec<Node<T>>,
    head: Link,
    tail: Link,
    size: i32,
    /// Where the last look by index ended: the index and the node.
    visited: Cell<Option<(i32, usize)>>,
}

/// `adt.DoublyLinkedList<T>`; cloning the handle aliases the same list,
/// as copying a Java reference does.
pub struct DList<T>(Rc<RefCell<Inner<T>>>);

impl<T> Clone for DList<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T: JObj> Default for DList<T> {
    fn default() -> Self {
        Self::new()
    }
}

fn npe_next_current() -> ! {
    super::npe("Cannot read field \"next\" because \"current\" is null")
}

impl<T: JObj> Inner<T> {
    fn new_node(&mut self, data: T) -> usize {
        self.nodes.push(Node {
            data,
            prev: None,
            next: None,
        });
        self.nodes.len() - 1
    }

    /// `getNodeAtIndex(index)`: walks from `head`, or on from the last look if
    /// it can. The result may be `null` when the chain is shorter than `size`.
    fn node_at(&self, index: i32) -> Link {
        let (mut at, mut current) = match self.visited.get() {
            Some((at, node)) if at <= index => (at, Some(node)),
            _ => (0, self.head),
        };
        while at < index {
            match current {
                Some(c) => current = self.nodes[c].next,
                None => npe_next_current(),
            }
            at += 1;
        }
        self.visited.set(current.map(|node| (at, node)));
        current
    }

    fn merge_sort(&mut self, head: Link, size: i32) -> Link {
        if size <= 1 {
            return head;
        }
        let Some(middle) = self.get_middle(head) else {
            super::npe("Cannot read field \"next\" because \"middle\" is null");
        };
        let next_to_middle = self.nodes[middle].next;
        self.nodes[middle].next = None;
        let left = self.merge_sort(head, (size + 1) / 2);
        let right = self.merge_sort(next_to_middle, size / 2);
        self.merge(left, right)
    }

    fn merge(&mut self, left: Link, right: Link) -> Link {
        let (mut left, mut right) = (left, right);
        let mut start = None;
        let mut last = None;
        while let (Some(l), Some(r)) = (left, right) {
            let next = if self.nodes[l].data.jcmp(&self.nodes[r].data) <= 0 {
                left = self.nodes[l].next;
                l
            } else {
                right = self.nodes[r].next;
                r
            };
            self.join(last, next);
            start = start.or(Some(next));
            last = Some(next);
        }
        let rest = left.or(right);
        if let Some(rest) = rest {
            self.join(last, rest);
        }
        start.or(rest)
    }

    /// Lets `next` follow `last`, or begin a chain if there is no `last`.
    fn join(&mut self, last: Link, next: usize) {
        if let Some(last) = last {
            self.nodes[last].next = Some(next);
        }
        self.nodes[next].prev = last;
    }

    fn get_middle(&self, head: Link) -> Link {
        let h = head?;
        let mut slow = h;
        let mut fast = h;
        while let Some(f1) = self.nodes[fast].next {
            let Some(f2) = self.nodes[f1].next else { break };
            slow = self.nodes[slow].next.unwrap_or(slow);
            fast = f2;
        }
        Some(slow)
    }
}

impl<T: JObj> DList<T> {
    pub fn new() -> Self {
        Self(Rc::new(RefCell::new(Inner {
            nodes: Vec::new(),
            head: None,
            tail: None,
            size: 0,
            visited: Cell::new(None),
        })))
    }

    /// `add(newEntry)`.
    pub fn add(&self, entry: T) -> bool {
        let size = self.size();
        self.add_at(entry, size)
    }

    /// `add(newEntry, index)`.
    pub fn add_at(&self, entry: T, index: i32) -> bool {
        let mut l = self.0.borrow_mut();
        if index < 0 || index > l.size {
            return false;
        }
        let new = l.new_node(entry);
        if index == 0 {
            let head = l.head;
            l.nodes[new].next = head;
            match head {
                Some(h) => l.nodes[h].prev = Some(new),
                None => l.tail = Some(new),
            }
            l.head = Some(new);
        } else if index == l.size {
            let tail = l.tail;
            l.nodes[new].prev = tail;
            match tail {
                Some(t) => l.nodes[t].next = Some(new),
                None => l.head = Some(new),
            }
            l.tail = Some(new);
        } else {
            let Some(current) = l.node_at(index) else {
                super::npe("Cannot read field \"prev\" because \"current\" is null");
            };
            let prev = l.nodes[current].prev;
            l.nodes[new].prev = prev;
            l.nodes[new].next = Some(current);
            match prev {
                Some(p) => l.nodes[p].next = Some(new),
                None => super::npe("Cannot assign field \"next\" because \"prevNode\" is null"),
            }
            l.nodes[current].prev = Some(new);
        }
        if index < l.size {
            l.visited.set(None);
        }
        l.size += 1;
        true
    }

    /// `remove(index)`; `None` is Java's `null` for an out-of-range index.
    pub fn remove(&self, index: i32) -> Option<T> {
        let mut l = self.0.borrow_mut();
        if index < 0 || index >= l.size {
            return None;
        }
        let removed;
        if l.size == 1 {
            removed = l.head;
            l.head = None;
            l.tail = None;
        } else if index == 0 {
            removed = l.head;
            let Some(h) = l.head else {
                super::npe("Cannot read field \"next\" because \"this.head\" is null");
            };
            let next = l.nodes[h].next;
            l.head = next;
            match next {
                Some(n) => l.nodes[n].prev = None,
                None => super::npe("Cannot assign field \"prev\" because \"this.head\" is null"),
            }
        } else if index == l.size - 1 {
            removed = l.tail;
            let Some(t) = l.tail else {
                super::npe("Cannot read field \"prev\" because \"this.tail\" is null");
            };
            let prev = l.nodes[t].prev;
            l.tail = prev;
            match prev {
                Some(p) => l.nodes[p].next = None,
                None => super::npe("Cannot assign field \"next\" because \"this.tail\" is null"),
            }
        } else {
            let Some(current) = l.node_at(index) else {
                super::npe("Cannot read field \"prev\" because \"current\" is null");
            };
            removed = Some(current);
            let prev = l.nodes[current].prev;
            let next = l.nodes[current].next;
            match prev {
                Some(p) => l.nodes[p].next = next,
                None => super::npe("Cannot assign field \"next\" because \"current.prev\" is null"),
            }
            match next {
                Some(n) => l.nodes[n].prev = prev,
                None => super::npe("Cannot assign field \"prev\" because \"current.next\" is null"),
            }
        }
        l.visited.set(None);
        l.size -= 1;
        match removed {
            Some(r) => Some(l.nodes[r].data.clone()),
            None => super::npe("Cannot read field \"data\" because \"removedNode\" is null"),
        }
    }

    /// `clear()`.
    pub fn clear(&self) {
        let mut l = self.0.borrow_mut();
        l.nodes.clear();
        l.head = None;
        l.tail = None;
        l.size = 0;
        l.visited.set(None);
    }

    /// `size()`.
    pub fn size(&self) -> i32 {
        self.0.borrow().size
    }

    /// `isEmpty()`.
    pub fn is_empty(&self) -> bool {
        self.size() == 0
    }

    /// `contains(element)`.
    pub fn contains(&self, element: &T) -> bool {
        self.position_of(element) != -1
    }

    /// `positionOf(element)`.
    pub fn position_of(&self, element: &T) -> i32 {
        let l = self.0.borrow();
        let mut current = l.head;
        let mut index = 0;
        while let Some(c) = current {
            if l.nodes[c].data.jeq(element) {
                return index;
            }
            current = l.nodes[c].next;
            index += 1;
        }
        -1
    }

    /// `get(index)`; `None` is Java's `null` for an out-of-range index.
    pub fn get(&self, index: i32) -> Option<T> {
        let l = self.0.borrow();
        if index < 0 || index >= l.size {
            return None;
        }
        match l.node_at(index) {
            Some(n) => Some(l.nodes[n].data.clone()),
            None => super::npe(
                "Cannot read field \"data\" because the return value of \"adt.DoublyLinkedList.getNodeAtIndex(int)\" is null",
            ),
        }
    }

    /// `set(index, element)`.
    pub fn set(&self, index: i32, element: T) {
        let mut l = self.0.borrow_mut();
        if index < 0 || index >= l.size {
            return;
        }
        match l.node_at(index) {
            Some(n) => l.nodes[n].data = element,
            None => super::npe(
                "Cannot assign field \"data\" because the return value of \"adt.DoublyLinkedList.getNodeAtIndex(int)\" is null",
            ),
        }
    }

    /// `sort()`: merge-sorts the chain, then resets `head` and `tail`.
    pub fn sort(&self) {
        let mut l = self.0.borrow_mut();
        l.visited.set(None);
        let head = l.head;
        let size = l.size;
        let head = l.merge_sort(head, size);
        l.head = head;
        if let Some(h) = head {
            l.nodes[h].prev = None;
        }
        let mut tail = head;
        while let Some(t) = tail {
            match l.nodes[t].next {
                Some(n) => tail = Some(n),
                None => break,
            }
        }
        l.tail = tail;
    }

    /// `for (T e : list)`: walks `next` links from `head`, reading each
    /// node's successor before the loop body runs, as Java's iterator does.
    pub fn iter(&self) -> DIter<T> {
        let head = self.0.borrow().head;
        DIter {
            list: self.clone(),
            current: head,
        }
    }

    /// `toString()`: every element from `head` followed by a newline.
    pub fn to_jstring(&self) -> String {
        let mut sb = String::new();
        for e in self.iter() {
            sb.push_str(&e.jstr());
            sb.push('\n');
        }
        sb
    }
}

pub struct DIter<T> {
    list: DList<T>,
    current: Link,
}

impl<T: JObj> Iterator for DIter<T> {
    type Item = T;
    fn next(&mut self) -> Option<T> {
        let c = self.current?;
        let l = self.list.0.borrow();
        let data = l.nodes[c].data.clone();
        self.current = l.nodes[c].next;
        Some(data)
    }
}

/// `adt.LinkedQueue<T>`.
pub struct Queue<T>(Rc<RefCell<VecDeque<T>>>);

impl<T> Clone for Queue<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T: Clone> Default for Queue<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: Clone> Queue<T> {
    pub fn new() -> Self {
        Self(Rc::new(RefCell::new(VecDeque::new())))
    }
    pub fn enqueue(&self, element: T) {
        self.0.borrow_mut().push_back(element);
    }
    pub fn dequeue(&self) -> Option<T> {
        self.0.borrow_mut().pop_front()
    }
    /// `for (T e : queue)`, from front to rear.
    pub fn iter(&self) -> std::vec::IntoIter<T> {
        let elements: Vec<T> = self.0.borrow().iter().cloned().collect();
        elements.into_iter()
    }
    pub fn peek(&self) -> Option<T> {
        self.0.borrow().front().cloned()
    }
    pub fn is_empty(&self) -> bool {
        self.0.borrow().is_empty()
    }
    pub fn size(&self) -> i32 {
        i32::try_from(self.0.borrow().len()).unwrap_or(i32::MAX)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Expected values were observed from the fixed Java
    /// `adt.DoublyLinkedList`: `sort()` keeps every node and a later `add`
    /// lands at the end.
    #[test]
    fn sort_orders_the_whole_list() {
        let cases: [(&[i32], &str); 6] = [
            (&[3, 1, 2], "1\n2\n3\n"),
            (&[1, 2, 3], "1\n2\n3\n"),
            (&[2, 1], "1\n2\n"),
            (&[5, 4, 3, 2, 1], "1\n2\n3\n4\n5\n"),
            (&[1, 3, 2, 4], "1\n2\n3\n4\n"),
            (&[], ""),
        ];
        for (input, sorted) in cases {
            let l: DList<i32> = DList::new();
            for v in input {
                l.add(*v);
            }
            l.sort();
            assert_eq!(l.to_jstring(), sorted, "sort of {input:?}");
            assert_eq!(l.size(), i32::try_from(input.len()).unwrap_or(0));
            l.add(9);
            assert_eq!(
                l.to_jstring(),
                format!("{sorted}9\n"),
                "add after sort of {input:?}"
            );
            l.add_at(0, 0);
            assert_eq!(l.size(), i32::try_from(input.len()).unwrap_or(0) + 2);
            assert_eq!(l.get(0), Some(0), "add at 0 after sort of {input:?}");
        }
    }

    /// A look by index goes on from the last one, unless the list has changed
    /// before that place.
    #[test]
    fn get_finds_the_element_after_any_change() {
        let l: DList<i32> = DList::new();
        let mut expected: Vec<i32> = Vec::new();
        let check = |expected: &[i32], change: &str| {
            for i in [1, 0, 2, 2, 3, 4, 1] {
                let found = l.get(i);
                let right = usize::try_from(i).ok().and_then(|i| expected.get(i));
                assert_eq!(found.as_ref(), right, "get({i}) after {change}");
            }
        };
        for v in [5, 3, 4, 1, 2] {
            l.add(v);
            expected.push(v);
            check(&expected, "add at the end");
        }
        l.add_at(9, 2);
        expected.insert(2, 9);
        check(&expected, "add in the middle");
        l.add_at(8, 0);
        expected.insert(0, 8);
        check(&expected, "add at the start");
        for i in [3, 0] {
            assert_eq!(l.remove(i), Some(expected.remove(i as usize)));
            check(&expected, "remove");
        }
        l.set(1, 7);
        expected[1] = 7;
        check(&expected, "set");
        l.sort();
        expected.sort_unstable();
        check(&expected, "sort");
        l.clear();
        check(&[], "clear");
        l.add(6);
        check(&[6], "clear and add");
    }

    #[test]
    fn iteration_survives_removal() {
        let l: DList<i32> = DList::new();
        for v in [1, 2, 3, 4] {
            l.add(v);
        }
        let mut seen = Vec::new();
        for v in l.iter() {
            seen.push(v);
            if v == 2 {
                l.remove(l.position_of(&2));
            }
        }
        assert_eq!(seen, vec![1, 2, 3, 4]);
        assert_eq!(l.to_jstring(), "1\n3\n4\n");
    }
}
