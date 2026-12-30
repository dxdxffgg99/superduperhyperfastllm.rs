//! A zero-weight mixture of Boolean experts.
use std::marker::PhantomData;

pub trait Decoder<const N: usize> {
    fn decode(seed: u8) -> [u8; N];
}

pub trait Wire {
    fn read(seed: u8) -> bool;
}

pub struct Input<const I: usize>;

impl<const I: usize> Wire for Input<I> {
    fn read(seed: u8) -> bool {
        seed & (1 << I) != 0
    }
}

macro_rules! gate {
    ($name:ident, $op:tt) => {
        pub struct $name<L,R>(PhantomData<(L,R)>);

        impl<L: Wire,R: Wire> Wire for $name<L,R> {
            fn read(seed: u8) -> bool {
                L::read(seed) $op R::read(seed)
            }
        }
    };
}

gate!(And, &);
gate!(Or, |);
gate!(Xor, ^);

pub struct Not<W>(PhantomData<W>);

impl<W: Wire> Wire for Not<W> {
    fn read(seed: u8) -> bool {
        !W::read(seed)
    }
}

pub struct Committee<A, B, C>(PhantomData<(A, B, C)>);

impl<A: Wire, B: Wire, C: Wire> Wire for Committee<A, B, C> {
    fn read(seed: u8) -> bool {
        let votes = [A::read(seed), B::read(seed), C::read(seed)];
        votes.into_iter().filter(|vote| *vote).count() >= 2
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn majority_tolerates_one_rogue_expert() {
        type Panel = Committee<Input<0>, Input<1>, Input<2>>;
        for seed in 0u8..8 {
            assert_eq!(Panel::read(seed), seed.count_ones() >= 2);
        }
    }
}
