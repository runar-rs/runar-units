use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LN1<V, U>
where
    V: QuantityNum,
    U: LN1Unit,
{
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: LN1Unit> Display for LN1<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, "{}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: LN1Unit> Dimension for LN1<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

impl_dimension_ops!(LN1, LN1Unit);

impl_dimension_mul_with_unit!(
    LN1, LN1Unit,
    l_1::L1, l_1::L1Unit
    => scalar, ()
);
impl_dimension_mul_with_unit!(
    LN1, LN1Unit,
    l_2::L2, l_2::L2Unit
    => l_1::L1, l_1::Meter
);
impl_dimension_mul_with_unit!(
    LN1, LN1Unit,
    l_3::L3, l_3::L3Unit
    => l_2::L2, l_2::SquareMeter
);

pub trait LN1Unit: Unit {}

#[derive(Debug, Clone, Copy)]
pub struct PerMeter;
impl Unit for PerMeter {
    const ABBREVIATION: &'static str = "m⁻¹";
}
impl LN1Unit for PerMeter {}

impl PerMeter {
    pub fn new<V: QuantityNum>(value: V) -> LN1<V, PerMeter> {
        LN1 {
            unit: PhantomData,
            value,
        }
    }
}