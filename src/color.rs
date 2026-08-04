use crate::vec3::Vec3;
use crate::interval::Interval;
/*
In C++, an include is basically a preprocessing copy paste of the header file inside the file you included it in.

In rust, basically you need to add mod vec3; somewhere, to add it to the list of things that will compile (The crate)

Basically all that use does is it lets you shorten its name,

Otherwise, once added a mod vec3; in the main, you can call it always with crate::vec3::Vec3
*/



pub type Color = Vec3; //Basically, using color = vec3 in c++

pub fn write_color(pixel_color: &Color){
    let r = pixel_color.x();
    let g = pixel_color.y();
    let b = pixel_color.z();


    let intensity = Interval::new(0.0, 0.999);

    let rbyte = (255.999 * intensity.clamp(r)) as i32;
    let gbyte = (255.999 * intensity.clamp(g)) as i32;
    let bbyte = (255.999 * intensity.clamp(b    )) as i32;

    println!("{} {} {}", rbyte, gbyte, bbyte);
}