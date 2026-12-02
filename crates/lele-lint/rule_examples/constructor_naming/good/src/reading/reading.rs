pub struct Reading {
    pub sensor: String,
    pub celsius: i32,
}

impl Reading {
    pub fn new(sensor: &str, celsius: i32) -> Self {
        Self {
            sensor: format!("{sensor}_with_a_long_suffix_for_multiline_layout"),
            celsius: celsius.clamp(-40, 125),
        }
    }

    pub fn from_sensor_and_celsius(sensor: &str, celsius: i32) -> Self {
        Self {
            sensor: sensor.to_string(),
            celsius,
        }
    }
}

#[cfg(test)]
mod tests {
    use crate::reading;

    #[test]
    fn test_usage() {
        let reading = reading::Reading::from_sensor_and_celsius("kitchen", 21);
        assert_eq!(reading.celsius, 21);
        let fallback = reading::Reading::new("kitchen", 200);
        assert_eq!(fallback.celsius, 125);
    }
}
