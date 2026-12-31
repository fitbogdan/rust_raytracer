use std::{cell::UnsafeCell};
use std::{thread};


struct UnsafeSlice <'a> {
    slice: &'a [UnsafeCell<i32>]
}


unsafe impl <'a >Send for UnsafeSlice <'a> {}
unsafe impl <'a >Sync for UnsafeSlice <'a> {}

impl <'a> UnsafeSlice <'a>{
    pub fn new(slice: &'a mut [i32]) -> Self{
        let arr = slice as *mut [i32] as *const [UnsafeCell<i32>];

        Self{
            slice : unsafe{&*arr}
        }
    }

    pub unsafe fn write(&self, index: usize, value: i32){
        let ptr = self.slice[index].get();

        unsafe{
            *ptr = value;
        }
    }

    pub unsafe fn print(&self){

        

    }
}



fn main(){
    let mut list: Vec<i32> = Vec::new();
    list.push(10);
    list.push(20);
    list.push(30);

    let o1 = UnsafeSlice::new(&mut list);
    // let o2 = UnsafeSlice::new(&mut list);


    thread::spawn (move ||{
        unsafe{
            o1.write(1, 100);
        }
    });


    
}
