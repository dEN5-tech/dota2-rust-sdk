use core::alloc::{GlobalAlloc, Layout};
use core::cell::{Cell, UnsafeCell};
use core::ptr::{self, NonNull};
use linked_list_allocator::LockedHeap;

const HEAP_SIZE: usize = 2 * 1024 * 1024;
const BIN_SIZES: [usize; 5] = [16, 32, 64, 128, 256];

struct HeapMemory(UnsafeCell<[u8; HEAP_SIZE]>);

unsafe impl Sync for HeapMemory {}

static HEAP_MEM: HeapMemory = HeapMemory(UnsafeCell::new([0; HEAP_SIZE]));
static HEAP_INITED: InitedCell = InitedCell(Cell::new(false));

struct InitedCell(Cell<bool>);
unsafe impl Sync for InitedCell {}

struct FastWasmHeap {
    inner: LockedHeap,
    bins: UnsafeCell<[*mut u8; 5]>,
}

unsafe impl Sync for FastWasmHeap {}

impl FastWasmHeap {
    const fn empty() -> Self {
        Self {
            inner: LockedHeap::empty(),
            bins: UnsafeCell::new([ptr::null_mut(); 5]),
        }
    }

    #[inline]
    fn bin_index(layout: Layout) -> Option<usize> {
        if layout.align() > 16 {
            return None;
        }
        let size = layout.size().max(layout.align());
        if size <= 16 {
            Some(0)
        } else if size <= 32 {
            Some(1)
        } else if size <= 64 {
            Some(2)
        } else if size <= 128 {
            Some(3)
        } else if size <= 256 {
            Some(4)
        } else {
            None
        }
    }
}

unsafe impl GlobalAlloc for FastWasmHeap {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ensure_heap();
        if let Some(idx) = Self::bin_index(layout) {
            let bins = &mut *self.bins.get();
            let head = bins[idx];
            if !head.is_null() {
                bins[idx] = *(head as *mut *mut u8);
                return head;
            }
            let bin_layout = Layout::from_size_align_unchecked(BIN_SIZES[idx], 16);
            return self
                .inner
                .lock()
                .allocate_first_fit(bin_layout)
                .map_or(ptr::null_mut(), |nn| nn.as_ptr());
        }
        self.inner
            .lock()
            .allocate_first_fit(layout)
            .map_or(ptr::null_mut(), |nn| nn.as_ptr())
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        if ptr.is_null() {
            return;
        }
        if let Some(idx) = Self::bin_index(layout) {
            let bins = &mut *self.bins.get();
            *(ptr as *mut *mut u8) = bins[idx];
            bins[idx] = ptr;
            return;
        }
        if let Some(nn) = NonNull::new(ptr) {
            self.inner.lock().deallocate(nn, layout);
        }
    }

    unsafe fn realloc(&self, ptr: *mut u8, layout: Layout, new_size: usize) -> *mut u8 {
        if let Ok(new_layout) = Layout::from_size_align(new_size, layout.align()) {
            if let (Some(old_idx), Some(new_idx)) = (Self::bin_index(layout), Self::bin_index(new_layout)) {
                if old_idx == new_idx {
                    return ptr;
                }
            }
            let new_ptr = self.alloc(new_layout);
            if !new_ptr.is_null() {
                ptr::copy_nonoverlapping(ptr, new_ptr, layout.size().min(new_size));
                self.dealloc(ptr, layout);
            }
            return new_ptr;
        }
        ptr::null_mut()
    }
}

#[global_allocator]
static ALLOCATOR: FastWasmHeap = FastWasmHeap::empty();

#[inline]
pub fn ensure_heap() {
    if !HEAP_INITED.0.get() {
        HEAP_INITED.0.set(true);
        unsafe {
            let ptr = HEAP_MEM.0.get() as *mut u8;
            ALLOCATOR.inner.lock().init(ptr, HEAP_SIZE);
        }
    }
}

pub fn heap_stats() -> (usize, usize) {
    ensure_heap();
    let heap = ALLOCATOR.inner.lock();
    (heap.used(), heap.free())
}

struct WorldCell(UnsafeCell<Option<hecs::World>>);

// The addon invokes runtime callbacks serially on the game thread.
unsafe impl Sync for WorldCell {}

static ECS_WORLD: WorldCell = WorldCell(UnsafeCell::new(None));

pub fn with_world<R>(f: impl FnOnce(&mut hecs::World) -> R) -> R {
    ensure_heap();
    unsafe {
        let world = &mut *ECS_WORLD.0.get();
        if world.is_none() {
            *world = Some(hecs::World::new());
        }
        f(world.as_mut().unwrap())
    }
}
