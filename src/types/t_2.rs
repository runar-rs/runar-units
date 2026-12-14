


use core::fmt::Display;
use core::marker::PhantomData;

use crate::{Dimension, QuantityNum, Unit};
use crate::types::*;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct T2<V, U>
where
    V: QuantityNum,
    U: T2Unit,
{
    pub(crate) unit: PhantomData<U>,
    pub(crate) value: V,
}

impl<V: QuantityNum + Display, U: T2Unit> Display for T2<V, U> {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        Display::fmt(&self.value, f)?;
        write!(f, " {}", U::ABBREVIATION)
    }
}

impl<V: QuantityNum, U: T2Unit> Dimension for T2<V, U> {
    type ValueType = V;

    fn get(&self) -> &Self::ValueType {
        &self.value
    }
}

impl_dimension_ops!(T2, T2Unit);

impl_dimension_div_with_unit!(
    T2, T2Unit,
    t_1::T1, t_1::T1Unit
    => t_1::T1, t_1::Second
);

pub trait T2Unit: Unit {}

#[derive(Debug, Clone, Copy)]
pub struct SquareSecond;
impl Unit for SquareSecond {
    const ABBREVIATION: &'static str = "s²";
}
impl T2Unit for SquareSecond {}

impl SquareSecond {
    pub fn new<V: QuantityNum>(value: V) -> T2<V, SquareSecond> {
        T2 {
            unit: PhantomData,
            value,
        }
    }
}