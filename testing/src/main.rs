use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::AtomicI32;
use std::{cell::UnsafeCell};
use std::{thread};

#[derive(Copy, Clone)]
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


    let o = UnsafeSlice::new(&mut list);
    // let o1 = UnsafeSlice::new(&mut list);
    // let o2 = UnsafeSlice::new(&mut list);

    thread::scope(|s|{
        s.spawn(||{
            let o1 = o.clone();
            unsafe{
                o1.write(1, AtomicI32::new(2));
            }
            println!("Thread one");
        });

        s.spawn(||{
            let o2 = o.clone();

            unsafe{
                o2.write(2, AtomicI32::new(5));
            }

            println!("Thread Two");
        });



        println!("Finished thread execution");
    });
    
    println!("{:?}", list);
    
}
