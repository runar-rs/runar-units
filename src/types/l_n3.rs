
use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct LN3<V, U>
where
    V: QuantityNum,
    U: LN3Unit,
{
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: LN3Unit> Display for LN3<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: LN3Unit> Dimension for LN3<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

impl_dimension_ops!(LN3, LN3Unit);
impl_dimension_mul_with_unit!(
    LN3, LN3Unit,
    l_1::L1, l_1::L1Unit
    => l_n2::LN2, l_n2::PerSquareMeter
);
impl_dimension_mul_with_unit!(
    LN3, LN3Unit,
    l_n2::LN2, l_n2::LN2Unit
    => l_n1::LN1, l_n1::PerMeter
);
impl_dimension_mul_with_unit!(
    LN3, LN3Unit,
    l_3::L3, l_3::L3Unit
    => scalar, ()
);

impl_dimension_div_with_unit!(
    LN3, LN3Unit,
    l_n1::LN1, l_n1::LN1Unit
    => l_n2::LN2, l_n2::PerSquareMeter
);
impl_dimension_div_with_unit!(
    LN3, LN3Unit,
    l_n2::LN2, l_n2::LN2Unit
    => l_n1::LN1, l_n1::PerMeter
);

pub trait LN3Unit: Unit {}

#[derive(Debug, Clone, Copy)]
pub struct PerCubicMeter;