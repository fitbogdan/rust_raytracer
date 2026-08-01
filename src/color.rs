use crate::vec3::Vec3
/*
In C++, an include is basically a preprocessing copy paste of the header file inside the file you included it in.

In rust, basically you need to add mod vec3; somewhere, to add it to the list of things that will compile (The crate)

So basically use crate::vec3::Vec3 makes it so that it searches: "Use this executable from the crate"

*/



pub type Color = Vec3; //Basically, using color = vec3 in c++

pub fn write_color(pixel_color: &Color){
    let r = pixel_color.x();
    let g = pixel_color.y();
    let r = pixel_color.z();

    let rbyte = (255.999 * r) as i32;
    let gbyte = (255.999 * g) as i32;
    let bbyte = (255.999 * b) as i32;

    println!("{} {} {}", rbyte, gbyte, bbyte);
}