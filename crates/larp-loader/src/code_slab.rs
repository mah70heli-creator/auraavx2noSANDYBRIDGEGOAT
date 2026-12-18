//! Near executable trampoline slabs and safe writes into mapped title code.
use anyhow::{Context, Result, bail};
use std::ffi::c_void;
use windows_sys::Win32::System::Diagnostics::Debug::FlushInstructionCache;
use windows_sys::Win32::System::Memory::{MEM_COMMIT, MEM_RESERVE, MEM_RELEASE, PAGE_EXECUTE_READ, PAGE_EXECUTE_READWRITE, PAGE_READWRITE, VirtualAlloc, VirtualFree, VirtualProtect};
use windows_sys::Win32::System::Threading::GetCurrentProcess;
const GRANULARITY: usize = 0x10000;
const MAX_REL32: usize = 0x7fff_0000;
#[derive(Debug)]
pub struct CodeSlab { ptr: *mut u8, cap: usize }
unsafe impl Send for CodeSlab {}
impl CodeSlab {
 pub fn alloc_near(base: usize, image_span: usize, cap: usize) -> Result<Self> {
  let size=cap.next_multiple_of(0x1000); let origin=base.saturating_add(image_span/2);
  for step in 0..(MAX_REL32/GRANULARITY) { for sign in [1isize,-1] {
   let delta=(step*GRANULARITY) as isize*sign; let candidate=origin.checked_add_signed(delta).unwrap_or(0);
   if candidate==0 || candidate.abs_diff(base)>MAX_REL32 || candidate.abs_diff(base.saturating_add(image_span))>MAX_REL32 {continue;}
   // SAFETY: reserve an unused address range as a private executable-code slab.
   let p=unsafe{VirtualAlloc(candidate as *const c_void,size,MEM_RESERVE|MEM_COMMIT,PAGE_READWRITE)} as *mut u8;
   if !p.is_null(){return Ok(Self{ptr:p,cap:size});}
  }}
  bail!("unable to allocate {size:#x}-byte trampoline slab within rel32 range of image {base:#x}")
 }
 pub fn base_addr(&self)->usize{self.ptr as usize}
 pub fn cap(&self)->usize{self.cap}
 pub fn as_mut_slice(&mut self)->&mut [u8]{unsafe{std::slice::from_raw_parts_mut(self.ptr,self.cap)}}
 pub fn seal(&self,used:usize)->Result<()> { if used>self.cap {bail!("slab used {used} > capacity {}",self.cap)}; let mut old=0;
  // SAFETY: this is our allocation and it is fully populated before title code runs.
  if unsafe{VirtualProtect(self.ptr as *const c_void,self.cap,PAGE_EXECUTE_READ,&mut old)}==0 {bail!("VirtualProtect(code slab) failed: {}",std::io::Error::last_os_error())}
  // SAFETY: flush the generated code range in our allocation.
  unsafe{FlushInstructionCache(GetCurrentProcess(),self.ptr as _,used)}; Ok(()) }
}
impl Drop for CodeSlab { fn drop(&mut self){ if !self.ptr.is_null(){unsafe{VirtualFree(self.ptr as _,0,MEM_RELEASE)}; self.ptr=std::ptr::null_mut();}} }
/// Temporarily makes one mapped executable section writable, applies patches, restores its original protection and flushes instruction cache.
/// # Safety: section is mapped/readable and no title thread executes it during the write.
pub unsafe fn patch_code<T>(base:usize,len:usize,patch:impl FnOnce(&mut [u8])->Result<T>)->Result<T>{
 let mut old=0; // SAFETY: caller identifies a mapped title section and excludes concurrent execution.
 if unsafe{VirtualProtect(base as *const c_void,len,PAGE_EXECUTE_READWRITE,&mut old)}==0 {bail!("VirtualProtect({base:#x}, {len:#x}) failed: {}",std::io::Error::last_os_error())}
 let result=patch(unsafe{std::slice::from_raw_parts_mut(base as *mut u8,len)});
 let mut ignored=0; // SAFETY: restore protection returned by the OS above.
 unsafe{VirtualProtect(base as *const c_void,len,old,&mut ignored); FlushInstructionCache(GetCurrentProcess(),base as _,len)};
 result.context("patching executable title section")
}
