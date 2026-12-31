use std::ffi::c_void;

use bochscpu::hook::*;
use bochscpu::{Address, PhyAddress};

// these have to be hard coded otherwise cbindgen wont pick up on them
pub const BOCHSCPU_INSTR_IS_JMP_CONDITIONAL_NOT_TAKEN: u32 = 10;
const_assert_eq!(BOCHSCPU_INSTR_IS_JMP_CONDITIONAL_NOT_TAKEN, Branch::JmpConditionalNotTaken as u32);

pub const BOCHSCPU_INSTR_IS_JMP_CONDITIONAL_TAKEN: u32 = 11;
const_assert_eq!(BOCHSCPU_INSTR_IS_JMP_CONDITIONAL_TAKEN, Branch::JmpConditionalTaken as u32);

pub const BOCHSCPU_INSTR_IS_JMP: u32 = 12;
const_assert_eq!(BOCHSCPU_INSTR_IS_JMP, Branch::Jmp as u32);

pub const BOCHSCPU_INSTR_IS_JMP_INDIRECT: u32 = 13;
const_assert_eq!(BOCHSCPU_INSTR_IS_JMP_INDIRECT, Branch::JmpIndirect as u32);

pub const BOCHSCPU_INSTR_IS_CALL: u32 = 14;
const_assert_eq!(BOCHSCPU_INSTR_IS_CALL, Branch::Call as u32);

pub const BOCHSCPU_INSTR_IS_CALL_INDIRECT: u32 = 15;
const_assert_eq!(BOCHSCPU_INSTR_IS_CALL_INDIRECT, Branch::CallIndirect as u32);

pub const BOCHSCPU_INSTR_IS_RET: u32 = 16;
const_assert_eq!(BOCHSCPU_INSTR_IS_RET, Branch::Ret as u32);

pub const BOCHSCPU_INSTR_IS_IRET: u32 = 17;
const_assert_eq!(BOCHSCPU_INSTR_IS_IRET, Branch::Iret as u32);

pub const BOCHSCPU_INSTR_IS_INT: u32 = 18;
const_assert_eq!(BOCHSCPU_INSTR_IS_INT, Branch::Int as u32);

pub const BOCHSCPU_INSTR_IS_SYSCALL: u32 = 19;
const_assert_eq!(BOCHSCPU_INSTR_IS_SYSCALL, Branch::Syscall as u32);

pub const BOCHSCPU_INSTR_IS_SYSRET: u32 = 20;
const_assert_eq!(BOCHSCPU_INSTR_IS_SYSRET, Branch::Sysret as u32);

pub const BOCHSCPU_INSTR_IS_SYSENTER: u32 = 21;
const_assert_eq!(BOCHSCPU_INSTR_IS_SYSENTER, Branch::Sysenter as u32);

pub const BOCHSCPU_INSTR_IS_SYSEXIT: u32 = 22;
const_assert_eq!(BOCHSCPU_INSTR_IS_SYSEXIT, Branch::Sysexit as u32);

pub const BOCHSCPU_INSTR_IS_UIRET: u32 = 23;
const_assert_eq!(BOCHSCPU_INSTR_IS_UIRET, Branch::Uiret as u32);

pub const BOCHSCPU_HOOK_MEM_READ: u32 = 0;
const_assert_eq!(BOCHSCPU_HOOK_MEM_READ, MemAccess::Read as u32);

pub const BOCHSCPU_HOOK_MEM_WRITE: u32 = 1;
const_assert_eq!(BOCHSCPU_HOOK_MEM_WRITE, MemAccess::Write as u32);

pub const BOCHSCPU_HOOK_MEM_EXECUTE: u32 = 2;
const_assert_eq!(BOCHSCPU_HOOK_MEM_EXECUTE, MemAccess::Execute as u32);

pub const BOCHSCPU_HOOK_MEM_RW: u32 = 3;
const_assert_eq!(BOCHSCPU_HOOK_MEM_RW, MemAccess::RW as u32);

pub const BOCHSCPU_HOOK_MEM_SHADOW_STACK_READ: u32 = 4;
const_assert_eq!(BOCHSCPU_HOOK_MEM_SHADOW_STACK_READ, MemAccess::ShadowStackRead as u32);

pub const BOCHSCPU_HOOK_MEM_SHADOW_STACK_WRITE: u32 = 5;
const_assert_eq!(BOCHSCPU_HOOK_MEM_SHADOW_STACK_WRITE, MemAccess::ShadowStackWrite as u32);

pub const BOCHSCPU_HOOK_MEM_SHADOW_STACK_INVALID: u32 = 6;
const_assert_eq!(BOCHSCPU_HOOK_MEM_SHADOW_STACK_INVALID, MemAccess::ShadowStackInvalid as u32);

pub const BOCHSCPU_HOOK_MEM_SHADOW_STACK_RW: u32 = 7;
const_assert_eq!(BOCHSCPU_HOOK_MEM_SHADOW_STACK_RW, MemAccess::ShadowStackRW as u32);

pub const BOCHSCPU_HOOK_MEM_IMPLICIT_SUPERVISOR_READ: u32 = 8;
const_assert_eq!(BOCHSCPU_HOOK_MEM_IMPLICIT_SUPERVISOR_READ, MemAccess::ImplicitSupervisorRead as u32);

pub const BOCHSCPU_HOOK_MEM_IMPLICIT_SUPERVISOR_WRITE: u32 = 9;
const_assert_eq!(BOCHSCPU_HOOK_MEM_IMPLICIT_SUPERVISOR_WRITE, MemAccess::ImplicitSupervisorWrite as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_UC: u32 = 0;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_UC, MemType::Uc as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_WC: u32 = 1;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_WC, MemType::Wc as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_WT: u32 = 4;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_WT, MemType::Wt as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_WP: u32 = 5;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_WP, MemType::Wp as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_WB: u32 = 6;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_WB, MemType::Wb as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_UC_WEAK: u32 = 7;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_UC_WEAK, MemType::UcWeak as u32);

pub const BOCHSCPU_HOOK_MEMTYPE_INVALID: u32 = 8;
const_assert_eq!(BOCHSCPU_HOOK_MEMTYPE_INVALID, MemType::Invalid as u32);

pub const BOCHSCPU_HOOK_RESET_SOFTWARE: u32 = 10;
const_assert_eq!(BOCHSCPU_HOOK_RESET_SOFTWARE, ResetSource::Software as u32);

pub const BOCHSCPU_HOOK_RESET_HARDWARE: u32 = 11;
const_assert_eq!(BOCHSCPU_HOOK_RESET_HARDWARE, ResetSource::Hardware as u32);

pub const BOCHSCPU_HOOK_CACHE_INVD: u32 = 10;
const_assert_eq!(BOCHSCPU_HOOK_CACHE_INVD, CacheCntrl::Invd as u32);

pub const BOCHSCPU_HOOK_CACHE_WBINVD: u32 = 11;
const_assert_eq!(BOCHSCPU_HOOK_CACHE_WBINVD, CacheCntrl::Wbind as u32);

pub const BOCHSCPU_HOOK_PREFETCH_NTA: u32 = 0;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_NTA, PrefetchHint::Nta as u32);

pub const BOCHSCPU_HOOK_PREFETCH_T0: u32 = 1;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_T0, PrefetchHint::T0 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_T1: u32 = 2;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_T1, PrefetchHint::T1 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_T2: u32 = 3;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_T2, PrefetchHint::T2 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_HINT4: u32 = 4;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_HINT4, PrefetchHint::Hint4 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_HINT5: u32 = 5;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_HINT5, PrefetchHint::Hint5 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_HINT6: u32 = 6;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_HINT6, PrefetchHint::Hint6 as u32);

pub const BOCHSCPU_HOOK_PREFETCH_HINT7: u32 = 7;
const_assert_eq!(BOCHSCPU_HOOK_PREFETCH_HINT7, PrefetchHint::Hint7 as u32);

pub const BOCHSCPU_HOOK_TLB_CR0: u32 = 10;
const_assert_eq!(BOCHSCPU_HOOK_TLB_CR0, TlbCntrl::MovCr0 as u32);

pub const BOCHSCPU_HOOK_TLB_CR3: u32 = 11;
const_assert_eq!(BOCHSCPU_HOOK_TLB_CR3, TlbCntrl::MovCr3 as u32);

pub const BOCHSCPU_HOOK_TLB_CR4: u32 = 12;
const_assert_eq!(BOCHSCPU_HOOK_TLB_CR4, TlbCntrl::MovCr4 as u32);

pub const BOCHSCPU_HOOK_TLB_TASKSWITCH: u32 = 13;
const_assert_eq!(BOCHSCPU_HOOK_TLB_TASKSWITCH, TlbCntrl::TaskSwitch as u32);

pub const BOCHSCPU_HOOK_TLB_CONTEXTSWITCH: u32 = 14;
const_assert_eq!(
    BOCHSCPU_HOOK_TLB_CONTEXTSWITCH,
    TlbCntrl::ContextSwitch as u32
);

pub const BOCHSCPU_HOOK_TLB_INVLPG: u32 = 15;
const_assert_eq!(BOCHSCPU_HOOK_TLB_INVLPG, TlbCntrl::InvLpg as u32);

pub const BOCHSCPU_HOOK_TLB_INVEPT: u32 = 16;
const_assert_eq!(BOCHSCPU_HOOK_TLB_INVEPT, TlbCntrl::InvEpt as u32);

pub const BOCHSCPU_HOOK_TLB_INVVPID: u32 = 17;
const_assert_eq!(BOCHSCPU_HOOK_TLB_INVVPID, TlbCntrl::InvVpid as u32);

pub const BOCHSCPU_HOOK_TLB_INVPCID: u32 = 18;
const_assert_eq!(BOCHSCPU_HOOK_TLB_INVPCID, TlbCntrl::InvPcid as u32);

/// FFI Hook object
///
/// Full desciptions of hook points can be found here:
/// http://bochs.sourceforge.net/cgi-bin/lxr/source/instrument/instrumentation.txt
///
/// If the hook value is NULL it will be treated as a no-op, except for inp and
/// outp: there are no devices behind the i/o ports, so a guest in or out with
/// no inp/outp hook to handle it aborts the process. The value of the ctx
/// field will be passed as the first paramter to every hook and is fully
/// controlled by the API author
#[allow(non_camel_case_types)]
#[derive(Clone, Debug, Hash)]
#[repr(C)]
pub struct bochscpu_hooks_t {
    pub ctx: *mut c_void,

    pub reset: Option<extern "C" fn(*mut c_void, u32, u32)>,
    pub hlt: Option<extern "C" fn(*mut c_void, u32)>,
    pub mwait: Option<extern "C" fn(*mut c_void, u32, u64, usize, u32)>,

    pub branch_taken: Option<extern "C" fn(*mut c_void, u32, u32, u64, u64)>,
    pub branch_not_taken: Option<extern "C" fn(*mut c_void, u32, u32, u64, u64)>,
    pub far_branch: Option<extern "C" fn(*mut c_void, u32, u32, u16, u64, u16, u64)>,

    pub opcode:
        Option<extern "C" fn(*mut c_void, u32, *const c_void, *const u8, usize, bool, bool)>,
    pub interrupt: Option<extern "C" fn(*mut c_void, u32, u32)>,
    pub exception: Option<extern "C" fn(*mut c_void, u32, u32, u32)>,
    pub hw_interrupt: Option<extern "C" fn(*mut c_void, u32, u32, u16, u64)>,

    pub tlb_cntrl: Option<extern "C" fn(*mut c_void, u32, u32, u64)>,
    pub cache_cntrl: Option<extern "C" fn(*mut c_void, u32, u32)>,
    pub prefetch_hint: Option<extern "C" fn(*mut c_void, u32, u32, u32, u64)>,
    pub clflush: Option<extern "C" fn(*mut c_void, u32, u64, u64)>,

    pub before_execution: Option<extern "C" fn(*mut c_void, u32, *mut c_void)>,
    pub after_execution: Option<extern "C" fn(*mut c_void, u32, *mut c_void)>,
    pub repeat_iteration: Option<extern "C" fn(*mut c_void, u32, *mut c_void)>,

    pub inp: Option<extern "C" fn(*mut c_void, u16, usize)>,
    pub inp2: Option<extern "C" fn(*mut c_void, u16, usize, u32)>,
    pub outp: Option<extern "C" fn(*mut c_void, u16, usize, u32)>,

    pub lin_access: Option<extern "C" fn(*mut c_void, u32, u64, u64, usize, u32, u32, *const u8)>,
    pub phy_access: Option<extern "C" fn(*mut c_void, u32, u64, usize, u32, u32, *const u8)>,

    pub wrmsr: Option<extern "C" fn(*mut c_void, u32, u32, u64)>,

    pub vmexit: Option<extern "C" fn(*mut c_void, u32, u32, u64)>,

    pub svm_vmexit: Option<extern "C" fn(*mut c_void, u32, i64, u64, u64)>,

    pub cpuid: Option<extern "C" fn(*mut c_void, u32)>,
}

// like bochscpu's default Hooks::inp/outp: a guest asking for or sending data
// nothing provides shouldn't pass silently
fn unhandled_io(what: &str, addr: u16, len: usize) -> ! {
    panic!(
        "guest {} i/o port {:#x} ({} bytes), there are no devices to handle it. \
         Set the inp/outp hooks to allow port i/o",
        what, addr, len
    )
}

impl Hooks for bochscpu_hooks_t {
    fn reset(&mut self, id: u32, ty: ResetSource) {
        if let Some(f) = self.reset {
            f(self.ctx, id, ty as u32);
        }
    }

    fn hlt(&mut self, id: u32) {
        if let Some(f) = self.hlt {
            f(self.ctx, id);
        }
    }

    fn mwait(&mut self, id: u32, addr: PhyAddress, len: usize, flags: u32) {
        if let Some(f) = self.mwait {
            f(self.ctx, id, addr, len, flags);
        }
    }

    fn branch_taken(&mut self, id: u32, what: Branch, branch_pc: Address, new_pc: Address) {
        if let Some(f) = self.branch_taken {
            f(self.ctx, id, what as u32, branch_pc, new_pc);
        }
    }

    fn branch_not_taken(&mut self, id: u32, what: Branch, pc: Address, new_pc: Address) {
        if let Some(f) = self.branch_not_taken {
            f(self.ctx, id, what as u32, pc, new_pc);
        }
    }

    fn far_branch(
        &mut self,
        id: u32,
        what: Branch,
        branch_pc: (u16, Address),
        new_pc: (u16, Address),
    ) {
        if let Some(f) = self.far_branch {
            f(
                self.ctx,
                id,
                what as u32,
                branch_pc.0,
                branch_pc.1,
                new_pc.0,
                new_pc.1,
            );
        }
    }

    fn opcode(&mut self, id: u32, ins: *const c_void, opcode: &[u8], is_32: bool, is_64: bool) {
        if let Some(f) = self.opcode {
            f(
                self.ctx,
                id,
                ins,
                opcode.as_ptr(),
                opcode.len(),
                is_32,
                is_64,
            );
        }
    }

    fn interrupt(&mut self, id: u32, vector: u32) {
        if let Some(f) = self.interrupt {
            f(self.ctx, id, vector);
        }
    }

    fn exception(&mut self, id: u32, vector: u32, error_code: u32) {
        if let Some(f) = self.exception {
            f(self.ctx, id, vector, error_code);
        }
    }

    fn hw_interrupt(&mut self, id: u32, vector: u32, pc: (u16, Address)) {
        if let Some(f) = self.hw_interrupt {
            f(self.ctx, id, vector, pc.0, pc.1);
        }
    }

    fn tlb_cntrl(&mut self, id: u32, what: TlbCntrl, new_cr: Option<PhyAddress>) {
        let cr = new_cr.unwrap_or(0);
        if let Some(f) = self.tlb_cntrl {
            f(self.ctx, id, what as u32, cr);
        }
    }

    fn cache_cntrl(&mut self, id: u32, what: CacheCntrl) {
        if let Some(f) = self.cache_cntrl {
            f(self.ctx, id, what as u32);
        }
    }

    fn prefetch_hint(&mut self, id: u32, what: PrefetchHint, seg: u32, off: Address) {
        if let Some(f) = self.prefetch_hint {
            f(self.ctx, id, what as u32, seg, off);
        }
    }

    fn clflush(&mut self, id: u32, vaddr: Address, paddr: PhyAddress) {
        if let Some(f) = self.clflush {
            f(self.ctx, id, vaddr, paddr);
        }
    }

    fn before_execution(&mut self, id: u32, ins: *mut c_void) {
        if let Some(f) = self.before_execution {
            f(self.ctx, id, ins);
        }
    }

    fn after_execution(&mut self, id: u32, ins: *mut c_void) {
        if let Some(f) = self.after_execution {
            f(self.ctx, id, ins);
        }
    }

    fn repeat_iteration(&mut self, id: u32, ins: *mut c_void) {
        if let Some(f) = self.repeat_iteration {
            f(self.ctx, id, ins);
        }
    }

    fn inp(&mut self, addr: u16, len: usize) {
        match self.inp {
            Some(f) => f(self.ctx, addr, len),
            None => unhandled_io("read from", addr, len),
        }
    }

    fn inp2(&mut self, addr: u16, len: usize, val: u32) {
        if let Some(f) = self.inp2 {
            f(self.ctx, addr, len, val);
        }
    }

    fn outp(&mut self, addr: u16, len: usize, val: u32) {
        match self.outp {
            Some(f) => f(self.ctx, addr, len, val),
            None => unhandled_io("write to", addr, len),
        }
    }

    fn lin_access(
        &mut self,
        id: u32,
        vaddr: Address,
        paddr: Address,
        len: usize,
        memty: MemType,
        rw: MemAccess,
        data: &[u8],
    ) {
        if let Some(f) = self.lin_access {
            f(
                self.ctx,
                id,
                vaddr,
                paddr,
                len,
                memty as u32,
                rw as u32,
                data.as_ptr(),
            );
        }
    }

    fn phy_access(
        &mut self,
        id: u32,
        paddr: PhyAddress,
        len: usize,
        memty: MemType,
        rw: MemAccess,
        data: &[u8],
    ) {
        if let Some(f) = self.phy_access {
            f(
                self.ctx,
                id,
                paddr,
                len,
                memty as u32,
                rw as u32,
                data.as_ptr(),
            );
        }
    }

    fn wrmsr(&mut self, id: u32, msr: u32, val: u64) {
        if let Some(f) = self.wrmsr {
            f(self.ctx, id, msr, val);
        }
    }

    fn vmexit(&mut self, id: u32, reason: u32, qualification: u64) {
        if let Some(f) = self.vmexit {
            f(self.ctx, id, reason, qualification);
        }
    }

    fn svm_vmexit(&mut self, id: u32, reason: i64, exitinfo1: u64, exitinfo2: u64) {
        if let Some(f) = self.svm_vmexit {
            f(self.ctx, id, reason, exitinfo1, exitinfo2);
        }
    }

    fn cpuid(&mut self, id: u32) {
        if let Some(f) = self.cpuid {
            f(self.ctx, id);
        }
    }
}
