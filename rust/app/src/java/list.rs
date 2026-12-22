//! The original `adt` package: `DoublyLinkedList`, `ArrayList`, `LinkedQueue`.
//!
//! These are ported node for node, because the original's bugs are visible
//! on the console. The main one: `DoublyLinkedList.sort()` sorts the node
//! chain but throws the new head away, so `head`/`tail` keep pointing at
//! their old nodes, iteration from `head` sees only part of the chain, and
//! later operations can walk off the end (`NullPointerException`).
//!
//! Nodes live in an arena (`Vec<Node>`) and links are indices, so the exact
//! pointer structure, including detached and dangling nodes, is preserved.

use std::cell::RefCell;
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

    /// `getNodeAtIndex(index)`: walks `index` links from `head`; the result
    /// may be `null` when the chain is shorter than `size`.
    fn node_at(&self, index: i32) -> Link {
        let mut current = self.head;
        for _ in 0..index {
            match current {
                Some(c) => current = self.nodes[c].next,
                None => npe_next_current(),
            }
        }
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
        let Some(l) = left else { return right };
        let Some(r) = right else { return left };
        let result;
        if self.nodes[l].data.jcmp(&self.nodes[r].data) <= 0 {
            result = l;
            let rest = self.merge(self.nodes[l].next, right);
            self.nodes[result].next = rest;
        } else {
            result = r;
            let rest = self.merge(left, self.nodes[r].next);
            self.nodes[result].next = rest;
        }
        match self.nodes[result].next {
            Some(n) => self.nodes[n].prev = Some(result),
            None => super::npe("Cannot assign field \"prev\" because \"result.next\" is null"),
        }
        Some(result)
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

    /// `DoublyLinkedList.combine(list1, list2)`.
    pub fn combine(list1: &Self, list2: &Self) -> Self {
        let result = Self::new();
        for e in list1.iter() {
            result.add(e);
        }
        for e in list2.iter() {
            if !result.contains(&e) {
                result.add(e);
            }
        }
        result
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

/// `adt.ArrayList<T>`. Slots past `size` are `null`.
pub struct AList<T>(Rc<RefCell<Vec<Option<T>>>>);

impl<T> Clone for AList<T> {
    fn clone(&self) -> Self {
        Self(Rc::clone(&self.0))
    }
}

impl<T: JObj> Default for AList<T> {
    fn default() -> Self {
        Self::new()
    }
}

impl<T: JObj> AList<T> {
    pub fn new() -> Self {
        Self(Rc::new(RefCell::new(Vec::new())))
    }

    /// `add(newEntry)`; a `None` entry is Java's `add(null)`.
    pub fn add_opt(&self, entry: Option<T>) {
        self.0.borrow_mut().push(entry);
    }

    pub fn add(&self, entry: T) {
        self.add_opt(Some(entry));
    }

    /// `get(index)`: `None` for out of range (and for a stored `null`).
    pub fn get(&self, index: i32) -> Option<T> {
        let v = self.0.borrow();
        let i = usize::try_from(index).ok()?;
        v.get(i).cloned().flatten()
    }

    /// `sort()`: top-down merge sort over `[0, size)`, stable.
    pub fn sort(&self) {
        let mut v = self.0.borrow_mut();
        let n = v.len();
        if n > 1 {
            merge_sort(&mut v, 0, n - 1);
        }
    }

    /// `reverse()`.
    pub fn reverse(&self) {
        self.0.borrow_mut().reverse();
    }

    /// `size()`.
    pub fn size(&self) -> i32 {
        i32::try_from(self.0.borrow().len()).unwrap_or(i32::MAX)
    }

    /// `for (T e : list)`.
    pub fn items(&self) -> Vec<Option<T>> {
        self.0.borrow().clone()
    }

    /// `toString()`: elements up to the first `null`, each plus newline.
    pub fn to_jstring(&self) -> String {
        let mut sb = String::new();
        for e in self.0.borrow().iter() {
            match e {
                Some(e) => {
                    sb.push_str(&e.jstr());
                    sb.push('\n');
                }
                None => break,
            }
        }
        sb
    }
}

fn jcmp_opt<T: JObj>(a: &Option<T>, b: &Option<T>) -> i32 {
    match (a, b) {
        (Some(a), Some(b)) => a.jcmp(b),
        _ => super::npe(
            "Cannot invoke \"java.lang.Comparable.compareTo(Object)\" because \"L[i]\" is null",
        ),
    }
}

fn merge_sort<T: JObj>(arr: &mut [Option<T>], l: usize, r: usize) {
    if l < r {
        let m = (l + r) / 2;
        merge_sort(arr, l, m);
        merge_sort(arr, m + 1, r);
        let left: Vec<Option<T>> = arr[l..=m].to_vec();
        let right: Vec<Option<T>> = arr[m + 1..=r].to_vec();
        let (mut i, mut j, mut k) = (0, 0, l);
        while i < left.len() && j < right.len() {
            if jcmp_opt(&left[i], &right[j]) <= 0 {
                arr[k] = left[i].clone();
                i += 1;
            } else {
                arr[k] = right[j].clone();
                j += 1;
            }
            k += 1;
        }
        while i < left.len() {
            arr[k] = left[i].clone();
            i += 1;
            k += 1;
        }
        while j < right.len() {
            arr[k] = right[j].clone();
            j += 1;
            k += 1;
        }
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
