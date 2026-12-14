//! Velocity

use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

pub type Velocity<V, U> = L1_TN1<V, U>;

#[allow(non_camel_case_types)]
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct L1_TN1<V: QuantityNum, U: Unit> {
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: L1_TN1Unit> Display for L1_TN1<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: Unit> Dimension for L1_TN1<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

#[allow(non_camel_case_types)]
pub trait L1_TN1Unit: Unit {}

impl_dimension_ops!(L1_TN1, L1_TN1Unit);

impl_dimension_mul_with_unit!(
    L1_TN1, L1_TN1Unit,
    t_1::T1, t_1::T1Unit
    => l_1::L1, l_1::Meter
);

impl_dimension_div_with_unit!(
    L1_TN1, L1_TN1Unit,
    l_1::L1, l_1::L1Unit
    => t_n1::TN1, t_n1::Hertz
);

pub struct MeterPerSecond;
impl Unit for MeterPerSecond {
    const ABBREVIATION: &'static str = "m/s";
    const LATEX_ABBREVIATION: &'static str = "\\frac{\\text{m}}{\\text{s}}";
}
impl L1_TN1Unit for MeterPerSecond {}

impl MeterPerSecond {
    pub fn new<V: QuantityNum>(value: V) -> L1_TN1<V, MeterPerSecond> {
        L1_TN1 {
            unit: PhantomData,
            value,
        }
    }
}

pub struct KilometerPerHour;
impl Unit for KilometerPerHour {
    const ABBREVIATION: &'static str = "km/h";
    const LATEX_ABBREVIATION: &'static str = "\\frac{\\text{km}}{\\text{h}}";
    const SCALE_TO_BASE: f64 = 1000.0 / 3600.0;
}
impl L1_TN1Unit for KilometerPerHour {}

impl KilometerPerHour {
    pub fn new<V: QuantityNum>(value: V) -> L1_TN1<V, KilometerPerHour> {
        L1_TN1 {
            unit: PhantomData,
            value,
        }
    }
}

impl_linear_unit_conversions!(
    L1_TN1;
    MeterPerSecond,
    KilometerPerHour,
);

#[cfg(test)]
mod tests {}
