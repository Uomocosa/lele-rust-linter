pub struct Reading {
    pub sensor: String,
    pub celsius: i32,
}

impl Reading {
    pub fn new(sensor: String) -> Self {
        Self {
            sensor: format!("{sensor}_with_a_long_suffix_for_multiline_layout"),
            celsius: 21,
        }
    }
}

impl From<reading::SensorName> for Reading {
    fn from(sensor: reading::SensorName) -> Self {
        Self {
            sensor: (*sensor).clone(),
            celsius: 21,
        }
    }
}
