//! This process's memory, read from `/proc/self` (for the script's `mem`
//! line and the benchmark).

/// Fields of `/proc/self/smaps_rollup` in KiB: (RSS, PSS, private).
fn rollup(text: &str) -> (u64, u64, u64) {
    let (mut rss, mut pss, mut private) = (0, 0, 0);
    for line in text.lines() {
        let Some((key, value)) = line.split_once(':') else { continue };
        let kib: u64 = value.split_whitespace().next().and_then(|v| v.parse().ok()).unwrap_or(0);
        match key {
            "Rss" => rss = kib,
            "Pss" => pss = kib,
            "Private_Clean" | "Private_Dirty" => private += kib,
            _ => {}
        }
    }
    (rss, pss, private)
}

/// "rss 312.4 MiB pss 290.1 MiB private 270.0 MiB", or why it couldn't be read.
pub fn summary() -> String {
    match std::fs::read_to_string("/proc/self/smaps_rollup") {
        Ok(text) => {
            let (rss, pss, private) = rollup(&text);
            let mib = |k: u64| k as f64 / 1024.0;
            format!("rss {:.1} MiB pss {:.1} MiB private {:.1} MiB", mib(rss), mib(pss), mib(private))
        }
        Err(e) => format!("unreadable ({e})"),
    }
}

/// Pss in KiB by what a mapping holds: CEF, the GPU drivers, malloc's
/// main heap, other anonymous memory (malloc's other arenas and large
/// blocks), shared memory (memfd, shm: a software Vulkan driver's
/// textures and the window's buffers), our own binary, the rest (other
/// libraries, fonts, stacks); and the rest's three largest by name.
#[derive(Debug, Default, PartialEq)]
struct Groups {
    cef: u64,
    gpu: u64,
    heap: u64,
    anon: u64,
    shared: u64,
    app: u64,
    other: u64,
    top: Vec<(String, u64)>,
    /// The shared group's two largest by name.
    top_shared: Vec<(String, u64)>,
}

/// Is this mapping shared memory (memfd, POSIX or System V shm)?
fn is_shared(path: &str) -> bool {
    path.starts_with("/memfd:") || path.starts_with("/dev/shm/") || path.starts_with("/SYSV") || path == "/drm"
}

/// Is this mapped file part of a graphics driver (Vulkan, GL, DRM)?
fn is_gpu(path: &str) -> bool {
    let name = path.rsplit('/').next().unwrap_or(path);
    path.starts_with("/dev/dri")
        || ["vulkan", "nvidia", "LLVM", "gallium", "libdrm", "libEGL", "libGL", "_dri", "dri_"]
            .iter()
            .any(|k| name.contains(k))
}

/// Groups the mappings of a `/proc/…/smaps` text; `exe` is our binary.
fn groups(text: &str, exe: &str) -> Groups {
    let mut g = Groups::default();
    let mut slot = 0;
    let mut name = String::new();
    let mut others: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    let mut shared: std::collections::HashMap<String, u64> = std::collections::HashMap::new();
    for line in text.lines() {
        let mut f = line.split_whitespace();
        let first = f.next().unwrap_or("");
        if first.contains('-') && first.chars().all(|c| c.is_ascii_hexdigit() || c == '-') {
            let path = f.nth(4).unwrap_or("");
            name = path.rsplit('/').next().unwrap_or(path).to_string();
            slot = if path.ends_with("/libcef.so") {
                0
            } else if is_gpu(path) {
                1
            } else if path == "[heap]" {
                2
            } else if path.is_empty() {
                3
            } else if is_shared(path) {
                4
            } else if path == exe {
                5
            } else {
                6
            };
        } else if first == "Pss:" {
            let kib: u64 = f.next().and_then(|v| v.parse().ok()).unwrap_or(0);
            *[&mut g.cef, &mut g.gpu, &mut g.heap, &mut g.anon, &mut g.shared, &mut g.app, &mut g.other][slot] += kib;
            match slot {
                4 => *shared.entry(name.clone()).or_default() += kib,
                6 => *others.entry(name.clone()).or_default() += kib,
                _ => {}
            }
        }
    }
    g.top = largest(others, 3);
    g.top_shared = largest(shared, 2);
    g
}

/// The `n` largest entries, ties by name.
fn largest(m: std::collections::HashMap<String, u64>, n: usize) -> Vec<(String, u64)> {
    let mut v: Vec<_> = m.into_iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1).then(a.0.cmp(&b.0)));
    v.truncate(n);
    v
}

/// "mem: pss 236.1 MiB = cef 83.0 gpu 25.3 heap 45.2 anon 37.7 shared 0.8
/// app 15.2 other 28.9 (libgtk-3.so.0 3.0, …); malloc in use 60.1 free
/// 20.3 mmapped 2.0", for `TRAILBOARD_PERF`.
/// `spare` is the renderer's window-sized textures kept between frames, in
/// bytes (`Renderer::spare_bytes`).
pub fn breakdown(spare: u64) -> String {
    let exe = std::fs::read_link("/proc/self/exe").map(|p| p.to_string_lossy().into_owned()).unwrap_or_default();
    let g = match std::fs::read_to_string("/proc/self/smaps") {
        Ok(text) => groups(&text, &exe),
        Err(e) => return format!("mem: unreadable ({e})"),
    };
    let m = |k: u64| k as f64 / 1024.0;
    let total = g.cef + g.gpu + g.heap + g.anon + g.shared + g.app + g.other;
    let named = |v: &[(String, u64)]| v.iter().map(|(n, k)| format!("{n} {:.1}", m(*k))).collect::<Vec<_>>().join(", ");
    let (used, free, mmapped) = malloc_counters();
    let b = |x: usize| x as f64 / (1024.0 * 1024.0);
    format!(
        "mem: pss {:.1} MiB = cef {:.1} gpu {:.1} heap {:.1} anon {:.1} shared {:.1} ({}) app {:.1} other {:.1} ({}); malloc in use {:.1} free {:.1} mmapped {:.1}; spare textures {:.1}",
        m(total), m(g.cef), m(g.gpu), m(g.heap), m(g.anon), m(g.shared), named(&g.top_shared), m(g.app), m(g.other), named(&g.top),
        b(used), b(free), b(mmapped), b(spare as usize)
    )
}

/// malloc's bytes in use, free, and in mappings of their own.
#[cfg(target_os = "linux")]
fn malloc_counters() -> (usize, usize, usize) {
    // SAFETY: mallinfo2 only reads glibc's own counters.
    let mi = unsafe { libc::mallinfo2() };
    (mi.uordblks, mi.fordblks, mi.hblkhd)
}

/// Only glibc has these counters (and only Linux the `/proc` files above).
#[cfg(not(target_os = "linux"))]
fn malloc_counters() -> (usize, usize, usize) {
    (0, 0, 0)
}

#[cfg(test)]
mod tests {
    use super::{groups, rollup, Groups};

    #[test]
    fn groups_mappings_by_what_they_hold() {
        let text = "\
7f00-7f10 r-xp 00000000 08:01 12 /opt/cef/libcef.so
Pss:                1000 kB
7f10-7f20 r-xp 00000000 08:01 13 /usr/lib/libvulkan_intel.so
Pss:                 200 kB
7f20-7f30 r-xp 00000000 08:01 14 /usr/lib/libnvidia-glcore.so.620.73.04
Pss:                  30 kB
7f30-7f40 rw-s 00000000 00:05 15 /dev/dri/renderD128
Pss:                   4 kB
5500-5600 rw-p 00000000 00:00 0 [heap]
Pss:                 500 kB
7f40-7f50 rw-p 00000000 00:00 0
Pss:                 300 kB
5400-5500 r-xp 00000000 08:01 16 /usr/bin/trailboard
Pss:                  70 kB
7f50-7f60 r--p 00000000 08:01 17 /usr/lib/libc.so.6
Pss:                   9 kB
7f60-7f70 rw-s 00000000 00:01 18 /memfd:lavapipe (deleted)
Pss:                8000 kB
7ffd-7ffe rw-p 00000000 00:00 0 [stack]
Pss:                   1 kB
";
        assert_eq!(
            groups(text, "/usr/bin/trailboard"),
            Groups {
                cef: 1000,
                gpu: 234,
                heap: 500,
                anon: 300,
                shared: 8000,
                app: 70,
                other: 10,
                top: vec![("libc.so.6".into(), 9), ("[stack]".into(), 1)],
                top_shared: vec![("memfd:lavapipe".into(), 8000)],
            }
        );
    }

    #[test]
    fn reads_the_rollup_fields() {
        let text = "55d0-7ffd ---p 00000000 00:00 0  [rollup]\n\
                    Rss:              300000 kB\n\
                    Pss:              250000 kB\n\
                    Pss_Anon:         200000 kB\n\
                    Shared_Clean:      40000 kB\n\
                    Private_Clean:     10000 kB\n\
                    Private_Dirty:    200000 kB\n";
        assert_eq!(rollup(text), (300000, 250000, 210000));
    }
}
