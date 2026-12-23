use crate::common::{infinity};


pub struct Interval{
    pub min: f64,
    pub max: f64,
}

impl Interval{

    pub const EMPTY: Interval = Interval{min: infinity, max: -infinity};

    pub const UNIVERSE: Interval = Interval{min: -infinity, max: infinity};

    pub fn default() -> Interval{
        Interval{min: infinity, max: -infinity} //Default interval is empty
    }

    pub fn new(mn: f64, mx: f64) -> Interval{
        Interval{min: mn, max: mx} //Default interval is empty
    }

    pub fn size(&self) -> f64{
        self.max - self.min
    }

    pub fn contains(&self, x: f64) -> bool{
        self.min <= x && self.max >= x
    }

    pub fn surrounds(&self, x: f64) -> bool{
        self.min < x && self.max > x
    }

    pub fn clamp(&self, x: f64) -> f64{
        if(x < self.min){
            return self.min;
        }

        if(x > self.max){
            return self.max;
        }

        x

    }


}

