// -----------------------------------------------------------------------------
// 'Ferrous Taipan' language - (c) 2027 Riley Lorenz
// -----------------------------------------------------------------------------

use gpoint::GPoint;

pub type Value = f64;

pub struct ValueArray {
    values: Vec<Value>,
}

impl ValueArray {
    pub fn new() -> ValueArray {
        ValueArray { values: Vec::new() }
    }

    pub fn write_value_array(&mut self, val: Value) {
        self.values.push(val);
    }

    pub fn get_value(&self, offset: usize) -> Value {
        self.values[offset]
    }

    pub fn len(&mut self) -> usize {
        self.values.len()
    }
}

pub fn write_value<W: std::io::Write + ?Sized>(out: &mut W, val: Value) -> Result<(), std::io::Error> {
    let val: f64 = val;
    write!(out, "{}", GPoint(val))?;

    Ok(())
}
