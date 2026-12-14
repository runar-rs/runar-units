

use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct T3<V, U>
where
    V: QuantityNum,
    U: T3Unit,
{
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: T3Unit> Display for T3<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: T3Unit> Dimension for T3<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

impl_dimension_ops!(T3, T3Unit);

impl_dimension_mul_with_unit!(
    T3, T3Unit,
    t_n1::TN1, t_n1::TN1Unit
    => t_2::T2, t_2::SquareSecond
);

impl_dimension_div_with_unit!(
    T3, T3Unit,
    t_1::T1, t_1::T1Unit
    => t_2::T2, t_2::SquareSecond
);
impl_dimension_div_with_unit!(
    T3, T3Unit,
    t_2::T2, t_2::T2Unit
    => t_1::T1, t_1::Second
);

pub trait T3Unit: Unit {}

#[derive(Debug, Clone, Copy)]
pub struct CubicSecond;
impl Unit for CubicSecond {
    const ABBREVIATION: &'static str = "s³";
}
impl T3Unit for CubicSecond {}

impl CubicSecond {
    pub fn new<V: QuantityNum>(value: V) -> T3<V, CubicSecond> {
        T3 {
            unit: PhantomData,
            value,
        }
    }
}