package adt;

import java.util.HashSet;
import java.util.Iterator;
import java.util.Set;

/**
 *
 * @author Team
 * @param <T>
 */
public class DoublyLinkedList<T> implements ListInterface<T>, Iterable<T> {

    private Node<T> head;
    private Node<T> tail;
    private int size;
    /** Where the last look by index ended, or null. The next one goes on from there if it can. */
    private Node<T> visited;
    private int visitedIndex;

    private static class Node<T> {

        T data;
        Node<T> prev;
        Node<T> next;

        Node(T data) {
            this.data = data;
        }
    }

    public DoublyLinkedList() {
        head = null;
        tail = null;
        size = 0;
    }

    @Override
    public boolean add(T newEntry) {
        return add(newEntry, size);
    }

    @Override
    public boolean add(T newEntry, int index) {
        if (index < 0 || index > size) {
            return false;
        }
        Node<T> newNode = new Node<>(newEntry);
        if (index == 0) {
            newNode.next = head;
            if (head != null) {
                head.prev = newNode;
            } else {
                tail = newNode;
            }
            head = newNode;
        } else if (index == size) {
            newNode.prev = tail;
            if (tail != null) {
                tail.next = newNode;
            } else {
                head = newNode;
            }
            tail = newNode;
        } else {
            Node<T> current = getNodeAtIndex(index);
            Node<T> prevNode = current.prev;
            newNode.prev = prevNode;
            newNode.next = current;
            prevNode.next = newNode;
            current.prev = newNode;
        }
        if (index < size) {
            visited = null;
        }
        size++;
        return true;
    }

    @Override
    public T remove(int index) {
        if (index < 0 || index >= size) {
            return null;
        }
        Node<T> removedNode;
        if (size == 1) {
            removedNode = head;
            head = null;
            tail = null;
        } else if (index == 0) {
            removedNode = head;
            head = head.next;
            head.prev = null;
        } else if (index == size - 1) {
            removedNode = tail;
            tail = tail.prev;
            tail.next = null;
        } else {
            Node<T> current = getNodeAtIndex(index);
            removedNode = current;
            current.prev.next = current.next;
            current.next.prev = current.prev;
        }
        visited = null;
        size--;
        return removedNode.data;
    }

    @Override
    public void clear() {
        head = null;
        tail = null;
        size = 0;
        visited = null;
    }

    @Override
    public int size() {
        return size;
    }

    @Override
    public boolean isEmpty() {
        return size == 0;
    }

    @Override
    public boolean contains(T element) {
        Node<T> current = head;
        while (current != null) {
            if (current.data.equals(element)) {
                return true;
            }
            current = current.next;
        }
        return false;
    }

    @Override
    public int positionOf(T element) {
        Node<T> current = head;
        int index = 0;
        while (current != null) {
            if (current.data.equals(element)) {
                return index;
            }
            current = current.next;
            index++;
        }
        return -1;
    }

    @Override
    public T get(int index) {
        if (index < 0 || index >= size) {
            return null;
        }
        return getNodeAtIndex(index).data;
    }

    @Override
    public void set(int index, T element) {
        if (index < 0 || index >= size) {
            return;
        }
        getNodeAtIndex(index).data = element;
    }

    private Node<T> getNodeAtIndex(int index) {
        if (visited == null || visitedIndex > index) {
            visited = head;
            visitedIndex = 0;
        }
        while (visitedIndex < index) {
            visited = visited.next;
            visitedIndex++;
        }
        return visited;
    }

    @Override
    public void sort() {
        visited = null;
        head = mergeSort(head, size);
        if (head != null) {
            head.prev = null;
        }
        tail = head;
        while (tail != null && tail.next != null) {
            tail = tail.next;
        }
    }

    private Node<T> mergeSort(Node<T> head, int size) {
        if (size <= 1) {
            return head;
        }

        Node<T> middle = getMiddle(head);
        Node<T> nextToMiddle = middle.next;
        middle.next = null;

        Node<T> left = mergeSort(head, (size + 1) / 2);
        Node<T> right = mergeSort(nextToMiddle, size / 2);

        return merge(left, right);
    }

    private Node<T> merge(Node<T> left, Node<T> right) {
        Node<T> start = new Node<>(null);
        Node<T> last = start;
        while (left != null && right != null) {
            if (((Comparable<T>) left.data).compareTo(right.data) <= 0) {
                last.next = left;
                left.prev = last;
                left = left.next;
            } else {
                last.next = right;
                right.prev = last;
                right = right.next;
            }
            last = last.next;
        }
        Node<T> rest = left != null ? left : right;
        last.next = rest;
        if (rest != null) {
            rest.prev = last;
        }
        return start.next;
    }

    private Node<T> getMiddle(Node<T> head) {
        if (head == null) {
            return head;
        }
        Node<T> slow = head, fast = head;
        while (fast.next != null && fast.next.next != null) {
            slow = slow.next;
            fast = fast.next.next;
        }
        return slow;
    }

    public void reverse() {
        visited = null;
        Node<T> current = head;
        while (current != null) {
            Node<T> next = current.next;
            current.next = current.prev;
            current.prev = next;
            current = next;
        }
        Node<T> first = head;
        head = tail;
        tail = first;
    }

    @Override
    public Iterator<T> iterator() {
        return new Iterator<T>() {
            private Node<T> current = head;

            @Override
            public boolean hasNext() {
                return current != null;
            }

            @Override
            public T next() {
                T data = current.data;
                current = current.next;
                return data;
            }
        };
    }

    @Override
    public String toString() {
        StringBuilder sb = new StringBuilder();
        Node<T> current = head;
        while (current != null) {
            sb.append(current.data).append("\n");
            current = current.next;
        }
        return sb.toString();
    }

    public static <T> DoublyLinkedList<T> combine(DoublyLinkedList<T> list1, DoublyLinkedList<T> list2) {
        DoublyLinkedList<T> result = new DoublyLinkedList<>();
        Set<T> found = new HashSet<>();
        for (T element : list1) {
            result.add(element);
            found.add(element);
        }
        for (T element : list2) {
            if (found.add(element)) {
                result.add(element);
            }
        }
        return result;
    }
}
