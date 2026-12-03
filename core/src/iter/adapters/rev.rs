//# 5
/// A double-ended iterator with the direction inverted.
///
/// This `struct` is created by the [`rev`] method on [`Iterator`]. See its
/// documentation for more.
///
/// [`rev`]: Iterator::rev
/// [`Iterator`]: trait.Iterator.html
#[derive(Clone, /*Debug*/)]
#[must_use = "iterators are lazy and do nothing unless consumed"]
#[stable(feature = "rust1", since = "1.0.0")]
pub struct Rev<T> {
    iter: T,
}

//# 19
impl<T> Rev<T> {
    pub(in crate::iter) fn new(iter: T) -> Rev<T> {
        Rev { iter }
    }
}

//# 44
#[stable(feature = "rust1", since = "1.0.0")]
//# 45
impl<I> Iterator for Rev<I>
where
    I: DoubleEndedIterator,
{
    type Item = <I as Iterator>::Item;

    #[inline]
    //# 52
    fn next(&mut self) -> Option<<I as Iterator>::Item> {
        self.iter.next_back()
    }
}

//# 95
#[stable(feature = "rust1", since = "1.0.0")]
//# 96
impl<I> DoubleEndedIterator for Rev<I>
where
    I: DoubleEndedIterator,
{
    #[inline]
    //# 101
    fn next_back(&mut self) -> Option<<I as Iterator>::Item> {
        self.iter.next()
    }
}
