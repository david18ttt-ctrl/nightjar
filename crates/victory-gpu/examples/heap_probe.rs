//! How large a shader-visible view heap this PC's graphics card takes:
//! `cargo run --release -p victory-gpu --example heap_probe`. Prints the
//! runtime's reported limit (OPTIONS19, where the runtime has it), the
//! resource binding tier, and the largest heap that could really be made.
#[cfg(windows)]
fn main() {
    use windows::Win32::Graphics::Direct3D::D3D_FEATURE_LEVEL_12_0;
    use windows::Win32::Graphics::Direct3D12::*;
    use windows::Win32::Graphics::Dxgi::*;
    // SAFETY: plain object creation and queries.
    unsafe {
        let factory: IDXGIFactory6 = CreateDXGIFactory2(DXGI_CREATE_FACTORY_FLAGS(0)).expect("factory");
        let adapter: IDXGIAdapter1 =
            factory.EnumAdapterByGpuPreference(0, DXGI_GPU_PREFERENCE_HIGH_PERFORMANCE).expect("adapter");
        let desc = adapter.GetDesc1().expect("desc");
        let name = String::from_utf16_lossy(&desc.Description).trim_end_matches('\0').to_owned();
        let mut device: Option<ID3D12Device> = None;
        D3D12CreateDevice(&adapter, D3D_FEATURE_LEVEL_12_0, &mut device).expect("device");
        let device = device.expect("device");
        let mut o0 = D3D12_FEATURE_DATA_D3D12_OPTIONS::default();
        let _ = device.CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS, (&raw mut o0).cast(), size_of_val(&o0) as u32);
        let mut o19 = D3D12_FEATURE_DATA_D3D12_OPTIONS19::default();
        let o19_ok = device
            .CheckFeatureSupport(D3D12_FEATURE_D3D12_OPTIONS19, (&raw mut o19).cast(), size_of_val(&o19) as u32)
            .is_ok();
        println!("adapter: {name}");
        println!("resource binding tier: {}", o0.ResourceBindingTier.0);
        println!(
            "OPTIONS19: {}",
            if o19_ok { format!("MaxViewDescriptorHeapSize {}", o19.MaxViewDescriptorHeapSize) } else { "not known to this runtime".into() }
        );
        let fits = |count: u32| -> bool {
            device
                .CreateDescriptorHeap::<ID3D12DescriptorHeap>(&D3D12_DESCRIPTOR_HEAP_DESC {
                    Type: D3D12_DESCRIPTOR_HEAP_TYPE_CBV_SRV_UAV,
                    NumDescriptors: count,
                    Flags: D3D12_DESCRIPTOR_HEAP_FLAG_SHADER_VISIBLE,
                    NodeMask: 0,
                })
                .is_ok()
        };
        for n in [1_000_000u32, 1_000_001, 1 << 20, 1_245_184, 1_507_328, 1 << 21] {
            println!("{n:>9}: {}", if fits(n) { "made" } else { "refused" });
        }
        let (mut lo, mut hi) = (1_000_000u32, 1u32 << 24);
        while lo + 1 < hi {
            let mid = lo + (hi - lo) / 2;
            if fits(mid) { lo = mid } else { hi = mid }
        }
        println!("largest made: {lo}");
    }
}

#[cfg(not(windows))]
fn main() {}
