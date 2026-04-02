#[cfg(not(any(target_env = "musl", target_env = "ohos")))]
use crate::errno::Errno;
use crate::sys::signal::SigSet;
#[cfg(not(any(target_env = "musl", target_env = "ohos")))]
use crate::Result;
#[cfg(not(any(target_env = "musl", target_env = "ohos")))]
use std::mem;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct UContext {
    context: libc::ucontext_t,
}

impl UContext {
    #[cfg(not(any(target_env = "musl", target_env = "ohos")))]
    pub fn get() -> Result<UContext> {
        let mut context = mem::MaybeUninit::<libc::ucontext_t>::uninit();
        let res = unsafe { libc::getcontext(context.as_mut_ptr()) };
        Errno::result(res).map(|_|
            UContext {
                context: unsafe { context.assume_init() },
            }
        )
    }

    #[cfg(not(any(target_env = "musl", target_env = "ohos")))]
    pub fn set(&self) -> Result<()> {
        let res = unsafe {
            libc::setcontext(&self.context as *const libc::ucontext_t)
        };
        Errno::result(res).map(drop)
    }

    pub fn sigmask_mut(&mut self) -> &mut SigSet {
        let sigmask_ptr_mut= &mut self.context.uc_sigmask as *mut libc::sigset_t
                as *mut SigSet;
        unsafe {
            &mut *sigmask_ptr_mut
        }
    }

    pub fn sigmask(&self) -> &SigSet {
        let sigmask_ptr = &self.context.uc_sigmask as *const libc::sigset_t
                as *const SigSet;
        unsafe {
            &*sigmask_ptr
        }
    }
}
