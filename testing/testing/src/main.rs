use std::cell::UnsafeCell;

#[derive(Copy, Clone, Debug)]

struct UnsafeSlice<'a, T>{
    slice: &'a [UnsafeCell<T>],
}

unsafe impl<'a, T: Send + Sync> Send for UnsafeSlice<'a, T> {}
unsafe impl<'a, T: Send + Sync> Sync for UnsafeSlice<'a, T> {}

impl <'a, T> UnsafeSlice<'a, T>{
    pub fn new(slice: &'a mut [T]) -> Self{
        let ptr = slice as *mut [T] as *const [UnsafeCell<T>];
        Self{
            slice: unsafe {&*ptr}
        }
    }

    pub unsafe fn write(&self, i: usize, value: T){
        let ptr = self.slice[i].get();
        *ptr = value;
    }
}


fn main() {
    let mut l = [[10;9];9];
    let x = UnsafeSlice::new(&mut l);

    let a: UnsafeCell<i32> = 42.into();


    unsafe{
        println!("{:?}", *x.slice[0].get());
        println!("{:?}", *a.get());
    }

    let mut l2 = [[1;9];9];
    println!("\n\n\n l2: {:?}, \n{:?}\n\n\n", &l2, &l2[0][1]);
    let mut l3 = [[1;9];9];

    let y: UnsafeCell<[[i32;9];9]> = UnsafeCell::new(l3);


    fn foo <'a, T> (l2: &'a mut [T]){
        let ptr = l2 as *mut [T] as *const UnsafeCell<T>;
        unsafe{

            println!("{:?}", *ptr.wrapping_add(0));
        }
    }
    foo(&mut l2);


    unsafe{
        println!("{:?}", &*y.get());
        let mut ptr = y.get();
        // *ptr.add(0) = 2;
        println!("{:?}", ptr);

        let slice = std::slice::from_raw_parts(ptr,9*9);
        println!("{:?}", slice[0][1][1]);
        // slice[1][1] = 2;
        // println!("{:?}", &*y.get());
    }
}
