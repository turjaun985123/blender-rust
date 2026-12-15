//! Rust port of `intern/cycles/device/cuda/queue.h` (own-word reimplementation over stand-ins).
pub const ORIGINAL_PATH: &str = "intern/cycles/device/cuda/queue.h";
pub const ORIGINAL_LINES: u32 = 61;
pub const STATUS: &str = "written";

/// Recorded CUDA queue operation (declaration surface).
#[derive(Clone, Debug, PartialEq)]
pub enum QueueOp {
    CreateStreamNonBlocking,
    DestroyStream,
    InitExecution,
    LoadImageInfo,
    Enqueue { kernel: usize, work_size: i32 },
    Synchronize,
    ZeroToDevice { size: usize },
    CopyToDevice { size: usize },
    CopyFromDevice { size: usize },
    CopyFromDeviceSynchronized { size: usize },
    CreateGraphicsInterop,
}

/// CUDA device queue declaration state: owning device plus stream.
#[derive(Clone, Debug, PartialEq)]
pub struct CudaDeviceQueue {
    pub device: u32,
    pub stream_set: bool,
    pub ops: Vec<QueueOp>,
}

impl CudaDeviceQueue {
    pub fn new(device: u32) -> Self {
        Self { device, stream_set: true, ops: vec![QueueOp::CreateStreamNonBlocking] }
    }
    pub fn stream(&self) -> Option<u64> {
        self.stream_set.then_some(self.device as u64 + 1)
    }
    pub fn record(&mut self, op: QueueOp) {
        self.ops.push(op);
    }
    pub fn destroy(&mut self) {
        self.stream_set = false;
        self.ops.push(QueueOp::DestroyStream);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn queue_lifecycle() {
        let mut queue = CudaDeviceQueue::new(2);
        assert_eq!(queue.stream(), Some(3));
        queue.record(QueueOp::Enqueue { kernel: 1, work_size: 100 });
        queue.destroy();
        assert_eq!(queue.stream(), None);
        assert_eq!(queue.ops.len(), 3);
    }
}
