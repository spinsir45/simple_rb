mod error;

use std::cmp;

use crate::error::RbError;

#[derive(Debug, Default)]
pub struct SimpleRB<T> {
    head: usize,
    tail: usize,
    capacity: usize,
    buf: Vec<T>,
}

impl<T: Default + Copy> SimpleRB<T> {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity + 1,
            buf: vec![T::default(); capacity],
            ..Default::default()
        }
    }

    /// Clears the buffer and resizes it to the new size.
    pub fn clear_and_resize(&mut self, capacity: usize) {
        self.capacity = capacity + 1;
        self.buf = vec![T::default(); capacity];
    }

    /// Resets the buffer to its default values.
    pub fn reset_buf(&mut self) {
        for value in self.buf.iter_mut() {
            *value = T::default();
        }
    }

    /// Calculates the index of where the pointer will be.
    fn get_new_pointer_index(&self, count: usize, pointer_index: usize) -> usize {
        (pointer_index + count) % self.capacity
    }

    /// Updates the head pointer.
    fn increment_head(&mut self, count: usize) {
        self.head = self.get_new_pointer_index(count, self.head);
    }

    /// Updates the tail pointer.
    fn increment_tail(&mut self, count: usize) {
        self.tail = self.get_new_pointer_index(count, self.tail);
    }

    /// Checks if the buffer is full.
    pub fn is_full(&self) -> bool {
        (self.head + 1) % self.capacity == self.tail
    }

    /// Checks if the buffer is empty.
    pub fn is_empty(&self) -> bool {
        self.head == self.tail
    }

    /// Checks if writing X additional values will overwrite unread data.
    pub fn will_overwrite(&self, size_of_additional: usize) -> bool {
        match self.head.cmp(&self.tail) {
            cmp::Ordering::Greater | cmp::Ordering::Equal => {
                let space = ((self.capacity - self.head) + self.tail) - 1;
                space < size_of_additional
            }
            cmp::Ordering::Less => {
                let space = (self.tail - self.head) - 1;
                space < size_of_additional
            }
        }
    }

    /// Gets the number of unread items.
    pub fn count_of_unread(&self) -> usize {
        match self.tail.cmp(&self.head) {
            cmp::Ordering::Equal => 0,
            cmp::Ordering::Greater => ((self.capacity - self.tail) + self.head) - 1,
            cmp::Ordering::Less => self.head - self.tail,
        }
    }

    /// Push items, potentially overwriting unread values.
    pub fn push_overwrite(&mut self, value: T) {
        self.buf[self.head] = value;
        self.increment_head(1);
    }

    /// Try's to push an item. Returns an error if the buffer is full.
    pub fn try_push(&mut self, value: T) -> Result<(), RbError> {
        // Check if the buffer ring is full.
        if self.is_full() {
            return Err(RbError::Full);
        }

        self.push_overwrite(value);
        Ok(())
    }

    /// Gets the number of spaces between the head and the end of the buffer.
    fn space_until_end_of_buf(&self) -> usize {
        self.capacity - self.head
    }

    /// Pushes data that will end up wrapping around to the start of the buffer.
    fn push_data_that_wraps_buf(&mut self, slice: &[T]) {
        // Push data from head to the end of the buffer.
        let split_slice_at = self.space_until_end_of_buf();
        self.buf[self.head..].copy_from_slice(&slice[..split_slice_at]);

        // Push data starting at the beginning of the buffer.
        let remainder = slice.len() - split_slice_at;
        self.buf[..remainder].copy_from_slice(&slice[split_slice_at..]);
        self.head = remainder;
    }

    /// Pushes a slice that will potentially overwrite unread data.
    pub fn push_slice_overwrite(&mut self, slice: &[T]) {
        // Trim the slice
        let slice = match slice.len() > self.capacity {
            true => {
                let slice_at = slice.len() - self.capacity;
                &slice[slice_at..]
            }
            false => slice,
        };

        if slice.len() > self.space_until_end_of_buf() {
            // pushes data that wraps around the buffer
            self.push_data_that_wraps_buf(slice);
        } else {
            // Pushes data in the does not wrap around the buffer.
            let upper_write_index = self.head + slice.len();
            self.buf[self.head..upper_write_index].copy_from_slice(slice);
            self.increment_head(slice.len());
        }
    }

    /// Pushes a slice of data onto the buffer. Returns an error if it will
    /// overwrite any data.
    pub fn try_push_slice(&mut self, slice: &[T]) -> Result<(), RbError> {
        if self.will_overwrite(slice.len()) {
            return Err(RbError::WillOverwrite);
        }

        self.push_slice_overwrite(slice);
        Ok(())
    }

    /// Pops the oldest value off of the buffer.
    pub fn pop_one(&mut self) -> Option<T> {
        if self.is_empty() {
            return None;
        }

        let item = self.buf.get(self.tail).copied();
        self.increment_tail(1);
        item
    }

    /// Pops all unread values off of the buffer.
    pub fn pop_all(&mut self) -> Option<Vec<T>> {
        let mut items: Vec<T> = Vec::new();
        match self.tail.cmp(&self.head) {
            cmp::Ordering::Equal => None,
            cmp::Ordering::Greater => {
                items.extend_from_slice(&self.buf[self.tail..]);
                items.extend_from_slice(&self.buf[..self.head]);
                self.tail = self.head;
                Some(items)
            }
            cmp::Ordering::Less => {
                items.extend_from_slice(&self.buf[self.tail..self.head]);
                self.tail = self.head;
                Some(items)
            }
        }
    }

    /// A vector of items sorted from oldest to newest.
    pub fn oldest_to_newest(&self) -> Vec<T> {
        let mut sorted_buf: Vec<T> = Vec::with_capacity(self.capacity);
        sorted_buf.extend_from_slice(&self.buf[self.head..]);
        sorted_buf.extend_from_slice(&self.buf[..self.head]);
        sorted_buf
    }
}
