use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicI32;
use std::{cell::UnsafeCell};
use std::{thread};


struct UnsafeSlice <'a> {
    slice: &'a [UnsafeCell<AtomicI32>]
}


unsafe impl <'a >Send for UnsafeSlice <'a> {}
unsafe impl <'a >Sync for UnsafeSlice <'a> {}

impl <'a> UnsafeSlice <'a>{
    pub fn new(slice: &'a mut [AtomicI32]) -> Self{
        let arr = slice as *mut [AtomicI32] as *const [UnsafeCell<AtomicI32>];

        Self{
            slice : unsafe{&*arr}
        }
    }

    pub unsafe fn write(&self, index: usize, value: AtomicI32){
        let ptr = self.slice[index].get();

        unsafe{
            *ptr = value;
        }
    }

    pub unsafe fn print(&self){

        

    }
}



fn main(){
    let mut list: Vec<AtomicI32> = Vec::new();
    list.push(AtomicI32::new(10));
    list.push(AtomicI32::new(20));
    list.push(AtomicI32::new(30));
    let list = UnsafeCell::new(list);
    // let o1 = UnsafeSlice::new(&mut list);
    // let o2 = UnsafeSlice::new(&mut list);

    let mut l1 = &list;
    let mut l2 = &list;

    thread::spawn (move ||{
        let l1 = l1 as *const UnsafeCell<Vec<AtomicI32>> as *mut Vec<AtomicI32>;
        let l1 = l1 as *mut [AtomicI32];

        unsafe{
            let o1 = UnsafeSlice::new(&l1);
        
            o1.write(1, AtomicI32::new(2));
        }
    });


    thread::spawn (move ||{
        let o2 = UnsafeSlice::new(&mut l2);

        unsafe{
            o2.write(2, AtomicI32::new(5));
        }
    });
    
}
