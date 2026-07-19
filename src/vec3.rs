#[derive(Debug, Clone, Copy)]

pub struct Vec3{
    pub e: [f64; 3],
}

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

    //Operators later

    pub fn length_squared(self) -> f64{
        self.e[0]*self.e[0]+self.e[1]*self.e[1]+self.e[2]*self.e[2]
    }

    pub fn length(self) -> f64{
        (length_squared()).sqrt()
    }
}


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
    }
}

