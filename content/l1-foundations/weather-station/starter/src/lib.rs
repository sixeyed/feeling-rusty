// House rule: debugging macros don't get shipped. Leave this line alone.
#![deny(clippy::dbg_macro)]

// weather station stuff
// TODO tidy this up before anyone else sees it!!
// temperatures are whole numbers, 215 means 21.5 degrees

// gets the lowest
pub fn lowest(readings: &Vec<i32>) -> i32 {
    let mut low = 9999;
    for i in 0..readings.len() {
        dbg!(i, readings[i], low);
        if readings[i] < low { low = readings[i]; }
    }
    return low;
}

// gets the lowest
pub fn highest(readings:&Vec<i32>)->i32{
    let mut high = -9999;
    for i in 0..readings.len() {
      if readings[i] > high {
            high = readings[i];
      }
    }
    return high;
}

pub fn spread(readings: &Vec<i32>) -> i32 {
    let gap = highest(readings) - lowest(readings);
    gap
}

// average
pub fn mean(readings: &Vec<i32>) -> f64 {
    if readings.len() == 0 { return -9999.0; }
    let mut total = 0;
    let mut count = 0;
    for r in readings {
        total = total + r;
        count = count + 1;
    }
    dbg!(total, count);
    return dbg!(total as f64 / count as f64);
}

pub fn is_frost(reading: i32) -> bool {
    if reading < 0 { return true; } else { return false; }
}

pub fn frost_count(readings: &Vec<i32>) -> usize {
    let mut count = 0;
    for i in 0..readings.len() {
        if is_frost(readings[i]) == true {
            count += 1;
        }
    }
    count
}

pub fn to_degrees(tenths: i32) -> f64 { tenths as f64 / 10.0 }

// rain is in mm.   under 0.2 doesnt count as rain
pub fn dry_days(rain_mm: &Vec<f64>) -> usize {
    let mut days = 0;
    for i in 0..rain_mm.len() {
        let amount = rain_mm[i] as f64;
        if amount < 0.2 { days += 1; }
    }
    days
}

// pub fn compass_point(degrees: u32) -> &'static str {
//     if degrees < 90 { "N" } else if degrees < 180 { "E" } else if degrees < 270 { "S" } else { "W" }
// }
pub fn compass_point(degrees: u32) -> &'static str {
    let points = ["N", "NE", "E", "SE",
                  "S", "SW", "W", "NW"];
    let index = (((degrees % 360) + 22) / 45) % 8;
    dbg!(degrees, index);
    return points[index as usize];
}

pub fn summary(readings: &Vec<i32>) -> String {
    let count = readings.len();
    let low = to_degrees(lowest(&readings));
    let high = to_degrees(highest(&readings));
    let average = mean(&readings) / 10.0;
    format!("{} readings: low {:.1}C, high {:.1}C, mean {:.1}C, frosts {}", readings.len(), low, high, average, frost_count(&readings))
}
