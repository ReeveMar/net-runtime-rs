use std::ops::{Deref, DerefMut};

#[repr(align(64))]
pub struct CachePadded<T>(T);
impl<T> CachePadded<T> {
    pub const fn new(val: T) -> Self {
        Self(val)
    }
}

impl<T> Deref for CachePadded<T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl<T> DerefMut for CachePadded<T> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.0
    }
}

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    fn test_alignment(){
        assert_eq!(std::mem::align_of::<CachePadded<std::sync::atomic::AtomicUsize>>(),64);
    }
    #[test]
    fn test_size(){
        assert_eq!(std::mem::size_of::<CachePadded<std::sync::atomic::AtomicUsize>>(),64);
    }
    #[test]
    fn test_cache_padding(){
        struct TestStruct{
            a: CachePadded<u64>,
            b: CachePadded<u64>,
        }
        let test= TestStruct{
            a: CachePadded::new(1),
            b: CachePadded::new(2),
        };
        let addr_a= &test.a as *const _ as usize;
        let addr_b= &test.b as *const _ as usize;
        let distance= addr_a.abs_diff(addr_b);
        assert!(distance>=64,"Expected addresses to be at least 64 bytes apart, but got {}",distance);

    }

    #[test]
    fn test_deref_and_deref_mut(){
        let mut padded= CachePadded::new(20usize);
        assert_eq!(*padded,20);
        *padded= 100;
        assert_eq!(*padded,100);
    }


}
