use cuda_core::{CudaContext, DeviceBuffer, LaunchConfig1D};
use cuda_device::{DisjointSlice, kernel, launch_bounds, launch_contract, thread};
use cuda_host::cuda_module;

#[cuda_module]
mod kernels {
  use super::*;

  #[kernel]
  #[launch_bounds(256)]
  #[launch_contract(domain = 1, block = (256, 1, 1))]
  pub fn double_array(mut x: DisjointSlice<f32>, n: u32) {
    let idx = thread::index_1d();
    if idx.get() < n as usize {
      if let Some(elem) = x.get_mut(idx) {
        *elem = *elem * 2.0;
      }
    }
  }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
  let ctx = CudaContext::new(0)?;
  let stream = ctx.default_stream();

  const N: usize = 1024;
  const THREADS: u32 = 256;

  let mut h: Vec<f32> = (0..N).map(|i| i as f32).collect();

  let mut d = DeviceBuffer::from_host(&stream, &h)?;

  // SAFETY: this package owns the embedded device bundle produced for the
  // kernels module above.
  let blocks = (N as u32).div_ceil(THREADS);
  let module = unsafe { kernels::load(&ctx)? };
  let prepared = module.prepare_double_array(LaunchConfig1D::new(blocks, THREADS, 0))?;
  module.double_array(&stream, &prepared, &mut d, N as u32)?;

  h = d.to_host_vec(&stream)?;

  let errors = (0..N).filter(|&i| h[i] != 2.0 * i as f32).count();
  if errors != 0 {
    return Err(format!("{errors} elements are wrong").into());
  }

  println!("h[1] = {}", h[1]);
  Ok(())
}
