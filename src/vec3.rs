use crate::common::{random_double_range, random_double};

#[derive(Debug, Clone, Copy)]


pub struct Vec3{
    pub e: [f64; 3],
}

#[allow(dead_code)]
impl Vec3{
    pub fn zero() -> Vec3{
        Vec3{ e : [0.0, 0.0, 0.0]}
    }
    pub fn new(e0: f64, e1: f64, e2: f64) -> Vec3{
        Vec3{ e : [e0, e1, e2]}
    }

    pub fn x(self) -> f64{
        self.e[0]
    }
    pub fn y(self) -> f64{
        self.e[1]
    }
    pub fn z(self) -> f64{
        self.e[2]
    }

    pub fn random_range(min: f64, max:f64) -> Vec3{
        Vec3::new(random_double_range(min,max),random_double_range(min,max),random_double_range(min,max))
    }

    pub fn random() -> Vec3{
        Vec3::new(random_double(), random_double(), random_double())
    }

    //Operators later

    pub fn length_squared(self) -> f64{
        self.e[0]*self.e[0]+self.e[1]*self.e[1]+self.e[2]*self.e[2]
    }

    pub fn length(self) -> f64{
        (self.length_squared()).sqrt()
    }

    //Return true if the vector is close to zero in all dimensions
    pub fn near_zero(&self) -> bool{
        let s = 1e-8;
        (self.e[0].abs() < s) && (self.e[1].abs() < s) && (self.e[2].abs() < s)
    }
}



pub fn reflect(ray: Vec3, normal: Vec3) -> Vec3{

    //Create a vector which gets reflected
    ray - 2 as f64 * dot(&ray,&normal)*normal

}

pub fn refract(uv: Vec3, n: Vec3, etai_over_etat: f64) -> Vec3{
    let cos_theta = dot(&-uv, &n).min(1.0);
    let r_out_perp: Vec3 = etai_over_etat * (uv + cos_theta*n);
    let r_out_parallel: Vec3 = -1.0 * ((1.0 - r_out_perp.length_squared()) as f64).abs().sqrt() * n;
    return r_out_perp + r_out_parallel;
}

pub fn random_unit_vector() -> Vec3{
    while true {
        let p = Vec3::random_range(-1.0,1.0);
        let lensq = p.length_squared();
        if 1e-160 <= lensq && lensq <= 1.0 {
            return p/lensq.sqrt();
        }
    }
    return Vec3::new(0.0,0.0,0.0);
}

pub fn random_in_unit_disk() -> Vec3{
    //Generate a random point inside a unit disk
    while true {
        let p : Vec3 = Vec3::new(random_double_range(-1.0,1.0), random_double_range(-1.0,1.0), 0.0);

        if p.length_squared() < 1.0{
            return p;
        }
    }

    Vec3::new(0.0,0.0,0.0)
}

pub fn random_on_hemisphere(normal: Vec3) -> Vec3{
    let on_unit_hemisphere = random_unit_vector();
    if(dot(&on_unit_hemisphere, &normal) > 0.0){//The same hemisphere as the normal
        return on_unit_hemisphere;
    } 
    else{
        return -on_unit_hemisphere;
    }
}




//Arithmetic Operators -------------------------------------------------

use std::ops::Add;
impl Add for Vec3{
    type Output = Vec3;

    fn add(self, other: Vec3) -> Vec3{
        Vec3::new(
            self.e[0]+other.e[0],
            self.e[1]+other.e[1],
            self.e[2]+other.e[2],
        )
    }
}


use std::ops::AddAssign;
impl AddAssign for Vec3{
    fn add_assign(&mut self, other: Vec3){
        self.e[0] += other.e[0];
        self.e[1] += other.e[1];
        self.e[2] += other.e[2];

        /*
            In param calls with ".", rust auto dereferences,
            But when using the whole value (self + other) or self = ...
            You have to dereference yourself,

            So this could also be written as:

            *self = *self + other;

        */
    }
}

use std::ops::Neg;
impl Neg for Vec3{
    type Output = Vec3;

    fn neg(self) -> Vec3{
        Vec3::new(
            -self.e[0],
            -self.e[1],
            -self.e[2],
        )
    }
}


use std::ops::Sub;
impl Sub for Vec3{
    type Output = Vec3;

    fn sub(self, other: Vec3) -> Vec3{
        self + (-other)
    }
}


use std::ops::SubAssign;
impl SubAssign for Vec3{
    fn sub_assign(&mut self, other: Vec3){
        *self = *self - other;
    }
}


use std::ops::{Index, IndexMut};

impl Index<usize> for Vec3{
    type Output = f64;

    fn index(&self, i: usize) -> &f64{
        &self.e[i]
    }
}

impl IndexMut<usize> for Vec3{

    fn index_mut(&mut self, i: usize) -> &mut f64{
        &mut self.e[i]
    }
}

use std::ops::MulAssign;
impl MulAssign<f64> for Vec3{
    fn mul_assign(&mut self, t: f64){
        self.e[0]*=t;
        self.e[1]*=t;
        self.e[2]*=t;
    }
}

use std::ops::Mul;
impl Mul for Vec3{
    type Output = Vec3;
    fn mul(self, other: Vec3) -> Vec3{
        Vec3::new(self.e[0]*other.e[0], self.e[1]*other.e[1], self.e[2]*other.e[2])
    }
}

//Vec3 * double
impl Mul<f64> for Vec3{
    type Output = Vec3;
    fn mul(self, other: f64) -> Vec3{
        Vec3::new(self.e[0]*other, self.e[1]*other, self.e[2]*other)
    }
}
//double * Vec3
impl Mul<Vec3> for f64{
    type Output = Vec3;
    fn mul(self, other: Vec3) -> Vec3{
        other * self
    }
}


use std::ops::DivAssign;
impl DivAssign<f64> for Vec3{
    fn div_assign(&mut self, t:f64){
        let i:f64 = 1.0;
        self.e[0]*= i/t;
        self.e[1]*=i/t;
        self.e[2]*=i/t;
    }
}

use std::ops::Div;
impl Div<f64> for Vec3{
    type Output = Vec3;
    fn div(self, other: f64) -> Vec3{
        self * (1.0/other)
    }
}

//^^^^ Arithmetic Operators -------------------------------------------------


//Helper Functions ----------------------------------------------------------

#[allow(dead_code)]
pub fn dot(u: &Vec3, v: &Vec3) -> f64{
    u.e[0]*v.e[0]+u.e[1]*v.e[1]+u.e[2]*v.e[2]
}

#[allow(dead_code)]
pub fn cross(u: &Vec3, v: &Vec3) -> Vec3{
    Vec3::new(
        u.e[1] * v.e[2] - u.e[2] * v.e[1],
        u.e[2] * v.e[0] - u.e[0] * v.e[2],
        u.e[0] * v.e[1] - u.e[1] * v.e[0]
    )
}

#[allow(dead_code)]
pub fn unit_vector(v: &Vec3) -> Vec3{
    *v/v.length()
}

//^^^Helper Functions ----------------------------------------------------------

//TODO: remove in production
#[allow(dead_code)]
pub type Point3 = Vec3;

use std::fmt;


//Like a print  
impl fmt::Display for Vec3{
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result{
        write!(f, "{} {} {}", self.e[0], self.e[1], self.e[2])
    }
}





//Line in the tutorial where I left off
/*
    Under:
        inline std::ostream& operator<<(std::ostream& out, const vec3& v) {
            return out << v.e[0] << ' ' << v.e[1] << ' ' << v.e[2];
        }

    I made the ostream operator<< with fmt::Display for Vec3

*/

