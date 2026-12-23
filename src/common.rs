use rand::Rng;

pub const infinity: f64 = std::f64::INFINITY;
pub const pi: f64 = 3.1415926535897932385;


pub fn degrees_to_radians(degrees: f64) -> f64{
    return degrees * pi / 180.0;
}

pub fn random_double_range(mn: f64, mx: f64) -> f64{
    //Random f64 from [min,max)
    rand::thread_rng().gen_range(mn..mx)
}

pub fn random_double() -> f64{
    random_double_range(0.0, 1.0)
}