use std::mem::MaybeUninit;
use std::str;
use core::fmt::{self, Write};

pub struct Fstring<const N: usize> {
  buf: MaybeUninit<[u8; N]>,
  len: usize
}

impl<const N: usize> Fstring<N> {
  pub fn new() -> Self {
    Self {
      buf: MaybeUninit::uninit(),
      len: 0
    }
  }
  
  #[inline(always)]
  fn buffer_mut(&mut self) -> &mut [u8; N] {
      unsafe { &mut *self.buf.as_mut_ptr() }
  }

  #[inline(always)]
  fn buffer_ref(&self) -> &[u8; N] {
    unsafe { &*self.buf.as_ptr() }
  }
 
  #[inline(always)] 
  pub fn push(&mut self, input: &str) {
    let needed = input.len();
    let len = self.len;
    if len + needed > N {
      panic!("max capacity of fstring is reached, please increase the capacity");
    }
    
    let buf = self.buffer_mut();
    buf[len..len + needed].copy_from_slice(input.as_bytes());
    
    self.len += needed;
  }
  
  #[inline(always)]
  pub fn as_str(&self) -> &str {
    unsafe { str::from_utf8_unchecked(&self.buffer_ref()[..self.len]) }
  }
 
  #[inline(always)] 
  pub fn len(&self) -> usize {
    self.len
  }
  
  #[inline(always)]
  pub fn capacity(&self) -> usize {
    N
  }
  
  #[inline(always)]
  pub fn clear(&mut self) {
    self.len = 0;
  }
  
}

impl<const N: usize> Write for Fstring<N> {
  #[inline(always)]
  fn write_str(&mut self, input: &str) -> fmt::Result {
    let needed = input.len();
    let len = self.len;
    
    if len + needed > N {
      panic!("max capacity of fstring is reached, please increase the capacity");
    }
    
    let buf = self.buffer_mut();
    buf[len..len + needed].copy_from_slice(input.as_bytes());
    
    self.len += needed;
    
    Ok(())
    
  }
}

impl<const N: usize> From<Fstring<N>> for String {
    #[inline(always)]
    fn from(f: Fstring<N>) -> Self {
        String::from(f.as_str())
    }
}
