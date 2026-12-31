use std::ffi::c_void;
use std::mem;
use std::ptr;

use bochscpu::cpu::*;

use crate::hook::bochscpu_hooks_t;

#[allow(non_camel_case_types)]
pub type bochscpu_cpu_t = *mut c_void;
#[allow(non_camel_case_types)]
pub type bochscpu_cpu_state_t = State;
#[allow(non_camel_case_types)]
pub type bochscpu_cpu_seg_t = Seg;
#[allow(non_camel_case_types)]
pub type bochscpu_cpu_global_seg_t = GlobalSeg;
#[allow(non_camel_case_types)]
pub type bochscpu_cpu_zmm_t = Zmm;
#[allow(non_camel_case_types)]
pub type bochscpu_cpu_f80_t = Float80;

// borrow the Cpu behind a handle from bochscpu_cpu_new/_from, without
// taking ownership of it
unsafe fn cpu<'a>(p: bochscpu_cpu_t) -> &'a Cpu {
    unsafe { &*(p as *const Cpu) }
}

/// Create a new Cpu
///
/// Create a new Cpu with the specified id. bochscpu is built for a single
/// cpu, so the id must be 0, any other id aborts.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_new(id: u32) -> bochscpu_cpu_t {
    unsafe {
        let c = Box::new(Cpu::new(id));
        Box::into_raw(c) as _
    }
}

/// Create a new Cpu
///
/// Instantiate an already existing cpu with the specified id, which must be
/// 0 like for `bochscpu_cpu_new`.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_from(id: u32) -> bochscpu_cpu_t {
    let c = Box::new(Cpu::from(id));
    Box::into_raw(c) as _
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_forget(p: bochscpu_cpu_t) {
    unsafe {
        let c: Box<Cpu> = Box::from_raw(p as _);

        mem::drop(c);
    }
}

/// Delete a cpu
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_delete(p: bochscpu_cpu_t) {
    unsafe {
        let c: Box<Cpu> = Box::from_raw(p as _);

        c.delete();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_mode(p: bochscpu_cpu_t) {
    unsafe {
        let c = cpu(p);

        c.set_mode();
    }
}

/// Start emulation
///
/// To hook emulation, pass in a NULL terminated list of one or more pointers to
/// bochscpu_hooks_t structs.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_run(p: bochscpu_cpu_t, h: *mut *mut bochscpu_hooks_t) {
    unsafe {
        let c = cpu(p);

        let mut prep = c.prepare();

        if h != ptr::null_mut() {
            let mut ii = h;

            loop {
                if *ii == ptr::null_mut() {
                    break;
                }

                prep = prep.register(&mut **ii);

                ii = ii.add(1);
            }
        }

        prep.run();
    }
}

/// Stop emulation
///
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_stop(p: bochscpu_cpu_t) {
    unsafe {
        let c = cpu(p);

        c.set_run_state(RunState::Stop);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_state(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_state_t) {
    unsafe {
        let c = cpu(p);

        *s = c.state();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_state(p: bochscpu_cpu_t, s: *const bochscpu_cpu_state_t) {
    unsafe {
        let c = cpu(p);

        c.set_state(&*s)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_state_no_flush(
    p: bochscpu_cpu_t,
    s: *const bochscpu_cpu_state_t,
) {
    unsafe {
        let c = cpu(p);

        c.set_state_no_flush(&*s)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_exception(p: bochscpu_cpu_t, vector: u32, error: u16) {
    unsafe {
        let c = cpu(p);

        c.set_exception(vector, Some(error))
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rax(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rax()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rax(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rax(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rcx(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rcx()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rcx(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rcx(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rdx(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rdx()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rdx(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rdx(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rbx(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rbx()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rbx(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rbx(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rsp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rsp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rsp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rsp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rbp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rbp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rbp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rbp(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rsi(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rsi()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rsi(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rsi(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rdi(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rdi()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rdi(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rdi(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r8(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r8()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r8(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r8(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r9(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r9()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r9(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r9(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r10(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r10()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r10(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r10(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r11(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r11()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r11(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r11(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r12(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r12()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r12(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r12(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r13(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r13()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r13(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r13(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r14(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r14()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r14(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r14(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_r15(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.r15()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_r15(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_r15(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rip(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rip()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rip(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rip(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_rflags(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.rflags()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_rflags(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_rflags(val);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_es(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.es();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_es(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_es(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cs(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.cs();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cs(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_cs(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_ss(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.ss();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_ss(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_ss(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_ds(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.ds();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_ds(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_ds(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fs(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.fs();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fs(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_fs(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_gs(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.gs();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_gs(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_gs(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_ldtr(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.ldtr();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_ldtr(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_ldtr(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_tr(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.tr();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_tr(p: bochscpu_cpu_t, s: *const bochscpu_cpu_seg_t) {
    unsafe {
        let c = cpu(p);

        c.set_tr(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_gdtr(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_global_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.gdtr();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_gdtr(
    p: bochscpu_cpu_t,
    s: *const bochscpu_cpu_global_seg_t,
) {
    unsafe {
        let c = cpu(p);

        c.set_gdtr(*s);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_idtr(p: bochscpu_cpu_t, s: *mut bochscpu_cpu_global_seg_t) {
    unsafe {
        let c = cpu(p);

        *s = c.idtr();
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_idtr(
    p: bochscpu_cpu_t,
    s: *const bochscpu_cpu_global_seg_t,
) {
    unsafe {
        let c = cpu(p);

        c.set_idtr(*s);
    }
}

// control registers

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cr0(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.cr0()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cr0(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_cr0(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cr4(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cr4()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cr4(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cr4(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cr8(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cr8()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cr8(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cr8(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_xcr0(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.xcr0()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_xcr0(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_xcr0(val)
    }
}

// debug registers

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr0(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.dr0()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr0(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_dr0(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr1(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.dr1()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr1(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_dr1(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr2(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.dr2()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr2(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_dr2(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr3(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.dr3()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr3(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_dr3(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr6(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.dr6()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr6(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_dr6(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_dr7(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.dr7()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_dr7(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_dr7(val)
    }
}

// cr2, cr3

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cr2(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cr2()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cr2(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cr2(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cr3(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cr3()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cr3(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cr3(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_zmm(
    p: bochscpu_cpu_t,
    idx: usize,
    z: *mut bochscpu_cpu_zmm_t,
) {
    unsafe {
        let c = cpu(p);

        *z = c.zmm(idx);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_zmm(
    p: bochscpu_cpu_t,
    idx: usize,
    z: *const bochscpu_cpu_zmm_t,
) {
    unsafe {
        let c = cpu(p);

        c.set_zmm(idx, *z)
    }
}

/// AVX-512 opmask register k0-k7
#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_opmask(p: bochscpu_cpu_t, idx: usize) -> u64 {
    unsafe {
        let c = cpu(p);

        c.opmask(idx)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_opmask(p: bochscpu_cpu_t, idx: usize, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_opmask(idx, val)
    }
}

// x87 and sse state

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fp_cw(p: bochscpu_cpu_t) -> u16 {
    unsafe {
        let c = cpu(p);

        c.fp_cw()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fp_cw(p: bochscpu_cpu_t, val: u16) {
    unsafe {
        let c = cpu(p);

        c.set_fp_cw(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fp_sw(p: bochscpu_cpu_t) -> u16 {
    unsafe {
        let c = cpu(p);

        c.fp_sw()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fp_sw(p: bochscpu_cpu_t, val: u16) {
    unsafe {
        let c = cpu(p);

        c.set_fp_sw(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fp_tw(p: bochscpu_cpu_t) -> u16 {
    unsafe {
        let c = cpu(p);

        c.fp_tw()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fp_tw(p: bochscpu_cpu_t, val: u16) {
    unsafe {
        let c = cpu(p);

        c.set_fp_tw(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fp_op(p: bochscpu_cpu_t) -> u16 {
    unsafe {
        let c = cpu(p);

        c.fp_op()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fp_op(p: bochscpu_cpu_t, val: u16) {
    unsafe {
        let c = cpu(p);

        c.set_fp_op(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_mxcsr(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.mxcsr()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_mxcsr(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_mxcsr(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_mxcsr_mask(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.mxcsr_mask()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_mxcsr_mask(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_mxcsr_mask(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_fp_st(
    p: bochscpu_cpu_t,
    idx: usize,
    f: *mut bochscpu_cpu_f80_t,
) {
    unsafe {
        let c = cpu(p);

        *f = c.fp_st(idx);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_fp_st(
    p: bochscpu_cpu_t,
    idx: usize,
    f: *const bochscpu_cpu_f80_t,
) {
    unsafe {
        let c = cpu(p);

        c.set_fp_st(idx, *f)
    }
}

// msrs

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_efer(p: bochscpu_cpu_t) -> u32 {
    unsafe {
        let c = cpu(p);

        c.efer()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_efer(p: bochscpu_cpu_t, val: u32) {
    unsafe {
        let c = cpu(p);

        c.set_efer(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_tsc(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.tsc()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_tsc(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_tsc(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_tsc_aux(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.tsc_aux()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_tsc_aux(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_tsc_aux(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_apic_base(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.apic_base()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_apic_base(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_apic_base(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_pat(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.pat()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_pat(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_pat(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_kernel_gs_base(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.kernel_gs_base()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_kernel_gs_base(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_kernel_gs_base(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_star(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.star()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_star(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_star(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_lstar(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.lstar()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_lstar(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_lstar(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cstar(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cstar()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cstar(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cstar(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_sfmask(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.sfmask()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_sfmask(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_sfmask(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_sysenter_cs(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.sysenter_cs()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_sysenter_cs(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_sysenter_cs(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_sysenter_eip(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.sysenter_eip()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_sysenter_eip(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_sysenter_eip(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_sysenter_esp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.sysenter_esp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_sysenter_esp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_sysenter_esp(val)
    }
}

// cet shadow stack state

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_ssp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.ssp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_ssp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_ssp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cet_control_u(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cet_control_u()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cet_control_u(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cet_control_u(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_cet_control_s(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.cet_control_s()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_cet_control_s(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_cet_control_s(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_pl0_ssp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.pl0_ssp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_pl0_ssp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_pl0_ssp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_pl1_ssp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.pl1_ssp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_pl1_ssp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_pl1_ssp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_pl2_ssp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.pl2_ssp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_pl2_ssp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_pl2_ssp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_pl3_ssp(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.pl3_ssp()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_pl3_ssp(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_pl3_ssp(val)
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_interrupt_ssp_table(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.interrupt_ssp_table()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_interrupt_ssp_table(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_interrupt_ssp_table(val)
    }
}

// seed for the cpu's rdrand/rdseed values, see bochscpu's Cpu::set_seed

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_seed(p: bochscpu_cpu_t) -> u64 {
    unsafe {
        let c = cpu(p);

        c.seed()
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn bochscpu_cpu_set_seed(p: bochscpu_cpu_t, val: u64) {
    unsafe {
        let c = cpu(p);

        c.set_seed(val)
    }
}
