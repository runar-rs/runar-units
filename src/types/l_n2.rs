
use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LN2<V, U>
where
    V: QuantityNum,
    U: LN2Unit,
{
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: LN2Unit> Display for LN2<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: LN2Unit> Dimension for LN2<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

impl_dimension_ops!(LN2, LN2Unit);

impl_dimension_mul_with_unit!(
    LN2, LN2Unit,
    l_1::L1, l_1::L1Unit
    => l_n1::LN1, l_n1::PerMeter
);

impl_dimension_mul_with_unit!(
    LN2, LN2Unit,
    l_2::L2, l_2::L2Unit
    => scalar, ()
);

impl_dimension_mul_with_unit!(
    LN2, LN2Unit,
    l_3::L3, l_3::L3Unit
    => l_1::L1, l_1::Meter
);

pub trait LN2Unit: Unit {}

#[derive(Debug, Clone, Copy)]
pub struct PerSquareMeter;
impl Unit for PerSquareMeter {
    const ABBREVIATION: &'static str = "m⁻²";
}
impl LN2Unit for PerSquareMeter {}

impl PerSquareMeter {
    pub fn new<V: QuantityNum>(value: V) -> LN2<V, PerSquareMeter> {
        LN2 {
            unit: PhantomData,
            value,
        }
    }
}