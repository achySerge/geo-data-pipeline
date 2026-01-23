use geo::{polygon, Area};

pub fn compute_area() -> f64 {
    let poly = polygon![
        (x: 0., y: 0.),
        (x: 5., y: 0.),
        (x: 5., y: 5.),
        (x: 0., y: 5.),
        (x: 0., y: 0.),
    ];
    poly.unsigned_area()
}
