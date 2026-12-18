//! Runtime CPU compatibility audit for mapped Xbox title images.
//!
//! This pass detects instructions that require post-Ivy-Bridge features. It is
//! deliberately diagnostic only: rewriting arbitrary x86-64 instruction
//! streams requires relocation-safe trampolines and exception handling.
use iced_x86::{Decoder, DecoderOptions, CpuidFeature, Mnemonic};
use larp_loader::LoadedImage;

#[derive(Default, Debug)]
pub struct CpuAudit {
    pub instructions: usize,
    pub unsupported: usize,
    pub avx2: usize,
    pub fma: usize,
    pub bmi: usize,
    pub f16c: usize,
    pub lzcnt_tzcnt: usize,
    pub other: usize,
}

/// Detect the host's common Ivy Bridge gaps and summarize instructions in
/// executable PE sections. Called while the image is mapped but before title
/// threads start, so it never races live code.
pub fn audit_image(name: &str, image: &LoadedImage) -> CpuAudit {
    let info = image.info();
    let base = image.base();
    let mut audit = CpuAudit::default();
    for sec in &info.sections {
        if sec.characteristics & 0x2000_0000 == 0 || sec.virtual_size == 0 {
            continue;
        }
        let len = sec.virtual_size.min(sec.file_size) as usize;
        if len == 0 { continue; }
        let start = base.saturating_add(sec.rva as usize);
        // SAFETY: LoadedImage owns the mapped PE image; section RVA and
        // virtual/file sizes are validated by the PE loader.
        let bytes = unsafe { std::slice::from_raw_parts(start as *const u8, len) };
        let mut decoder = Decoder::with_ip(64, bytes, start as u64, DecoderOptions::NONE);
        while decoder.can_decode() {
            let ins = decoder.decode();
            if ins.is_invalid() { continue; }
            audit.instructions += 1;
            let features = ins.cpuid_features();
            let avx2 = features.iter().any(|f| *f == CpuidFeature::AVX2);
            let fma = features.iter().any(|f| *f == CpuidFeature::FMA);
            let bmi = features.iter().any(|f| matches!(*f, CpuidFeature::BMI1 | CpuidFeature::BMI2));
            let f16c = features.iter().any(|f| *f == CpuidFeature::F16C);
            let zcnt = matches!(ins.mnemonic(), Mnemonic::Lzcnt | Mnemonic::Tzcnt);
            if avx2 || fma || bmi || f16c || zcnt {
                audit.unsupported += 1;
                audit.avx2 += usize::from(avx2);
                audit.fma += usize::from(fma);
                audit.bmi += usize::from(bmi);
                audit.f16c += usize::from(f16c);
                audit.lzcnt_tzcnt += usize::from(zcnt);
                audit.other += usize::from(!(avx2 || fma || bmi || f16c || zcnt));
            }
        }
    }
    if audit.unsupported != 0 {
        tracing::warn!(
            image = name, unsupported = audit.unsupported, avx2 = audit.avx2,
            fma = audit.fma, bmi = audit.bmi, f16c = audit.f16c,
            lzcnt_tzcnt = audit.lzcnt_tzcnt,
            "CPU audit found instructions unsupported by some Ivy Bridge CPUs; no rewrite was applied"
        );
    } else {
        tracing::info!(image = name, instructions = audit.instructions, "CPU audit found no AVX2/FMA/BMI/F16C/LZCNT/TZCNT instructions");
    }
    audit
}
