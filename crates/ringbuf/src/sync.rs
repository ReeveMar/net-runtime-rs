#[cfg(not(loom))]
pub use std::sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
};
#[cfg(not(loom))]
#[repr(transparent)]
pub struct UnsafeCell<T>{
    inner: std::cell::UnsafeCell<T>,
}
#[cfg(not(loom))]
impl<T> UnsafeCell<T> {
    pub fn new(val: T) -> Self {
        Self {
            inner: std::cell::UnsafeCell::new(val),
        }
    }

    pub fn with<R>(&self, f: impl FnOnce(*const T)->R)->R{
        f(self.inner.get() as *const T)

    }

    pub fn with_mut<R>(&self, f: impl FnOnce(*mut T)->R)->R{
        f(self.inner.get())
    }}



#[cfg(loom)]
pub use loom::{sync::{
    atomic::{AtomicBool, AtomicUsize, Ordering},
    Arc,
},cell::UnsafeCell,
};

#[cfg(test)]
mod tests{
    use super::*;
    #[test]
    #[cfg(not(loom))]
    fn test_unsafe_cell(){
        let cell= UnsafeCell::new(20);
        cell.with_mut(|ptr|unsafe{*ptr=30});
        assert_eq!(cell.with(|ptr|unsafe{*ptr}),30);
    }

    #[test]
    #[cfg(loom)]
    fn test_unsafe_cell_thread_safety(){
        loom::model(||{
            struct Shared{
                cell: UnsafeCell<usize>,
                ready: AtomicBool,
            }
            unsafe impl Sync for Shared{}
            let shared= Arc::new(Shared{
                cell: UnsafeCell::new(0),
                ready: AtomicBool::new(false),
            });
            let writer= {
                let shared= Arc::clone(&shared);
                loom::thread::spawn(move ||{
                    shared.cell.with_mut(|ptr|unsafe{*ptr=42});
                    shared.ready.store(true,Ordering::Release);
                })
            };
            let reader= {
                let shared= Arc::clone(&shared);
                loom::thread::spawn(move ||{
                    while !shared.ready.load(Ordering::Acquire){loom::thread::yield_now()}
                    let val= shared.cell.with(|ptr|unsafe{*ptr});
                    assert_eq!(val,42);
        })
    };
            writer.join().unwrap();
            reader.join().unwrap();
        });

    }
}