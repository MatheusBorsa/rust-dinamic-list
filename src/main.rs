use std::alloc::{Layout, alloc, dealloc};
use std::ops::Index;
use std::ptr;

pub struct RawVec<T> {
    ptr: *mut T,
    len: usize,
    cap: usize,
}

impl<T> RawVec<T> {
    pub fn new() -> Self {
        Self {
            ptr: ptr::null_mut(),
            len: 0,
            cap: 0,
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

    unsafe fn grow(&mut self) {
        let new_cap = if self.cap == 0 { 1 } else { self.cap * 2 };

        let new_layout = Layout::array::<T>(new_cap).unwrap();

        let new_ptr = alloc(new_layout) as *mut T;
        if new_ptr.is_null() {
            panic!("Allocation Failed")
        }

        for i in 0..self.len {
            ptr::write(new_ptr.add(i), ptr::read(self.ptr.add(i)));
        }

        if self.cap != 0 {
            let old_layout = Layout::array::<T>(self.cap).unwrap();
            dealloc(self.ptr as *mut u8, old_layout);
        }

        self.ptr = new_ptr;
        self.cap = new_cap;
    }

    pub fn len(&self) -> usize {
        self.len
    }
}

impl<T> Index<usize> for RawVec<T> {
    type Output = T;

    fn index(&self, index: usize) -> &Self::Output {
        if index >= self.len {
            panic!("Index out of bounds");
        }

        unsafe { &*self.ptr.add(index) }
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

fn main() {
    let mut arr = RawVec::new();

    arr.push(10);
    arr.push(20);
    arr.push(30);

    for i in 0..arr.len() {
        println!("Array[{i}] = {}", arr[i]);
    }
}
