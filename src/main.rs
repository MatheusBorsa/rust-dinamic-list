use std::alloc::{Layout, alloc, dealloc};
use std::marker::PhantomData;
use std::ops::Index;
use std::ops::IndexMut;
use std::ptr;

pub struct RawVec<T> {
    ptr: *mut T,
    len: usize,
    cap: usize,
    //Enforces ownership of T
    //Prevents use after free problem
    _marker: PhantomData<T>,
}

impl<T> RawVec<T> {
    pub fn new() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            cap: 0,
            _marker: PhantomData,
        }
    }

    pub fn with_capacity(capacity: usize) -> Self {
        if capacity == 0 {
            return Self::new();
        }

        unsafe {
            let layout = Layout::array::<T>(capacity).unwrap();
            let ptr = alloc(layout) as *mut T;

            if ptr.is_null() {
                panic!("Allocation failed");
            }

            Self {
                ptr,
                len: 0,
                cap: capacity,
                _marker: PhantomData,
            }
        }
    }

    pub fn push(&mut self, value: T) {
        if self.len == self.cap {
            unsafe { self.grow() };
        }

        unsafe {
            ptr::write(self.ptr.add(self.len), value);
        }

        self.len += 1;
    }

    pub fn pop(&mut self) -> Option<T> {
        if self.len == 0 {
            return None;
        }

        self.len -= 1;
        unsafe { Some(ptr::read(self.ptr.add(self.len))) }
    }

    pub fn get(&self, index: usize) -> Option<&T> {
        if index >= self.len {
            None
        } else {
            unsafe { Some(&*self.ptr.add(index)) }
        }
    }

    pub fn get_mut(&mut self, index: usize) -> Option<&mut T> {
        if index >= self.len {
            None
        } else {
            unsafe { Some(&mut *self.ptr.add(index)) }
        }
    }

    unsafe fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 4 } else { self.cap * 2 };
        let new_layout = Layout::array::<T>(new_cap).unwrap();
        let new_ptr = alloc(new_layout) as *mut T;

        if new_ptr.is_null() {
            panic!("Allocation Failed")
        }

        if self.cap != 0 {
            ptr::copy_nonoverlapping(self.ptr, new_ptr, self.len);

            let old_layout = Layout::array::<T>(self.cap).unwrap();
            dealloc(self.ptr as *mut u8, old_layout);
        }
        self.ptr = new_ptr;
        self.cap = new_cap;
    }

    pub fn len(&self) -> usize {
        self.len
    }

    pub fn capacity(&self) -> usize {
        self.cap
    }

    pub fn is_empty(&self) -> bool {
        unsafe {
            for i in 0..self.len {
                ptr::drop_in_place(self.ptr.add(i));
            }
        }
        return self.len == 0;
    }

    pub fn iter(&self) -> RawVecIter<T> {
        RawVecIter {
            vec: self,
            index: 0,
        }
    }
}

impl<T> Index<usize> for RawVec<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        self.get(index)
            .unwrap_or_else(|| panic!("Index {} out of bounds (len: {})", index, self.len))
    }
}

impl<T> IndexMut<usize> for RawVec<T> {
    fn index_mut(&mut self, index: usize) -> &mut Self::Output {
        let len = self.len;
        self.get_mut(index)
            .unwrap_or_else(|| panic!("Index {} out of bounds (len : {})", index, len))
    }
}

impl<T> Drop for RawVec<T> {
    fn drop(&mut self) {
        unsafe {
            for i in 0..self.len {
                ptr::drop_in_place(self.ptr.add(i));
            }

            if self.cap != 0 {
                let layout = Layout::array::<T>(self.cap).unwrap();
                dealloc(self.ptr as *mut u8, layout);
            }
        }
    }
}

impl<T> Default for RawVec<T> {
    fn default() -> Self {
        Self::new()
    }
}

pub struct RawVecIter<'a, T> {
    vec: &'a RawVec<T>,
    index: usize,
}

impl<'a, T> Iterator for RawVecIter<'a, T> {
    type Item = &'a T;

    fn next(&mut self) -> Option<Self::Item> {
        if self.index < self.vec.len() {
            let item = self.vec.get(self.index);
            self.index += 1;
            item
        } else {
            None
        }
    }
}

impl<T: std::fmt::Display> std::fmt::Display for RawVec<T> {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "[")?;
        for i in 0..self.len {
            if i > 0 {
                write!(f, ", ")?;
            }
            write!(f, "{}", self[i]);
        }
        write!(f, "]")
    }
}

fn main() {
    println!("=== Basic Operations ===");
    let mut arr = RawVec::new();
    arr.push(10);
    arr.push(20);
    arr.push(30);

    println!("Vector: {}", arr);
    println!("Length: {}, Capacity: {}", arr.len(), arr.capacity());

    println!("\n=== Indexing ===");
    for i in 0..arr.len() {
        println!("arr[{}] = {}", i, arr[i]);
    }

    println!("\n=== Mutable Indexing ===");
    arr[1] = 99;
    println!("After arr[1] = 99: {}", arr);

    println!("\n=== Safe Access ===");
    match arr.get(1) {
        Some(val) => println!("arr.get(1) = {}", val),
        None => println!("Index out of bounds"),
    }

    match arr.get(100) {
        Some(val) => println!("arr.get(100) = {}", val),
        None => println!("arr.get(100) is None (safe!)"),
    }

    println!("\n=== Pop Operations ===");
    while let Some(val) = arr.pop() {
        println!("Popped: {}", val);
    }
    println!("After popping all: length = {}", arr.len());

    println!("\n=== Iterator ===");
    let mut arr2 = RawVec::new();
    arr2.push(1);
    arr2.push(2);
    arr2.push(3);
    arr2.push(4);
    arr2.push(5);

    print!("Iterating: ");
    for val in arr2.iter() {
        print!("{} ", val);
    }
    println!();

    println!("\n=== Pre-allocated Capacity ===");
    let mut arr3 = RawVec::with_capacity(10);
    println!("Initial capacity: {}", arr3.capacity());
    arr3.push(100);
    println!(
        "After 1 push - len: {}, cap: {}",
        arr3.len(),
        arr3.capacity()
    );
}
