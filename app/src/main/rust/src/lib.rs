use std::ffi::c_void;
use std::sync::atomic::{AtomicBool, Ordering};
use std::thread;

static RUNNING: AtomicBool = AtomicBool::new(false);

type JNIEnv = *mut c_void;
type JObject = usize;

#[no_mangle]
pub unsafe extern "C" fn Java_com_strt1_x3fps_StressService_startNativeWorker(
    _env: JNIEnv,
    _this: JObject,
) -> i32 {
    if RUNNING.swap(true, Ordering::SeqCst) {
        return 0;
    }

    thread::spawn(|| worker_loop());
    0
}

#[no_mangle]
pub unsafe extern "C" fn Java_com_strt1_x3fps_StressService_stopNativeWorker(
    _env: JNIEnv,
    _this: JObject,
) -> i32 {
    RUNNING.store(false, Ordering::SeqCst);
    0
}

fn worker_loop() {
    let cpu_count = unsafe { libc::sysconf(libc::_SC_NPROCESSORS_ONLN) };
    if cpu_count > 0 {
        let cpu_count = cpu_count as usize;

        let mut set: libc::cpu_set_t = unsafe { std::mem::zeroed() };
        unsafe {
            if libc::sched_getaffinity(
                0,
                std::mem::size_of::<libc::cpu_set_t>(),
                &mut set,
            ) == 0
            {
                let mask = &mut set as *mut libc::cpu_set_t as *mut u8;
                for cpu in 0..cpu_count {
                    let byte_index = cpu / 8;
                    let bit_index = cpu % 8;
                    let byte = *mask.add(byte_index);
                    if byte & (1u8 << bit_index) != 0 {
                        std::ptr::write_bytes(mask, 0, std::mem::size_of::<libc::cpu_set_t>());
                        *mask.add(byte_index) = 1u8 << bit_index;
                        let _ = libc::sched_setaffinity(
                            0,
                            std::mem::size_of::<libc::cpu_set_t>(),
                            &set,
                        );
                        break;
                    }
                }
            }
        }
    }

    let mut buffer = vec![0u8; 16 * 1024 * 1024];
    unsafe {
        let page = libc::sysconf(libc::_SC_PAGESIZE) as usize;
        if page != 0 {
            let address = buffer.as_mut_ptr() as usize;
            let aligned = address & !(page - 1);
            let length = buffer.len() + (address - aligned);
            let _ = libc::mlock(aligned as *const c_void, length);
        }
    }

    while RUNNING.load(Ordering::SeqCst) {
        for byte in buffer.iter_mut() {
            *byte = byte.wrapping_add(1);
        }
        thread::yield_now();
    }

    unsafe {
        let _ = libc::munlock(
            buffer.as_mut_ptr() as *mut c_void,
            buffer.len(),
        );
    }
}
