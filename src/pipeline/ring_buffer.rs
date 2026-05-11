use ringbuf::HeapRb;
use ringbuf::Rb;
use std::sync::Arc;
use parking_lot::Mutex;

pub struct AudioRingBuffer {
    buffer: Arc<Mutex<HeapRb<f32>>>,
    capacity: usize,
}

impl AudioRingBuffer {
    pub fn new(capacity: usize) -> Self {
        let buffer = HeapRb::new(capacity);
        Self {
            buffer: Arc::new(Mutex::new(buffer)),
            capacity,
        }
    }

    pub fn write(&self, samples: &[f32]) -> usize {
        let mut buf = self.buffer.lock();
        let mut written = 0;
        for &sample in samples {
            if buf.push(sample).is_ok() {
                written += 1;
            } else {
                break;
            }
        }
        written
    }

    pub fn read(&self, output: &mut Vec<f32>, count: usize) -> usize {
        let mut buf = self.buffer.lock();
        output.clear();
        output.reserve(count);
        let mut read = 0;
        for _ in 0..count {
            if let Some(sample) = buf.pop() {
                output.push(sample);
                read += 1;
            } else {
                break;
            }
        }
        read
    }

    pub fn len(&self) -> usize {
        self.buffer.lock().len()
    }

    pub fn is_empty(&self) -> bool {
        let buf = self.buffer.lock();
        buf.len() == 0
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }
}
