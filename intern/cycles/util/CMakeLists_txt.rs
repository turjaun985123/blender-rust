//! Rust port of upstream Blender file `intern/cycles/util/CMakeLists.txt` (Cycles).
//! Self-contained: cross-file dependencies are local stand-ins.
pub const ORIGINAL_PATH: &str = "intern/cycles/util/CMakeLists.txt";
pub const ORIGINAL_LINES: u32 = 177;
pub const STATUS: &str = "written";

//! Build description ported as data: sources, headers, libraries, conditions.
pub const INCLUDE_DIRS: &[&str] = &[".."];
pub const SOURCES: &[&str] = &[
    "aligned_malloc.cpp", "colorspace.cpp", "debug.cpp", "guarded_allocator.cpp",
    "ies.cpp", "image_maketx.cpp", "image_metadata.cpp", "implicit_sharing.cpp",
    "log.cpp", "math_cdf.cpp", "md5.cpp", "murmurhash.cpp", "nanovdb.cpp",
    "openvdb.cpp", "path.cpp", "profiling.cpp", "string.cpp", "system.cpp",
    "task.cpp", "task_limiter.cpp", "thread.cpp", "time.cpp", "transform.cpp",
    "transform_avx2.cpp", "windows.cpp",
];
/// (visibility, target) pairs exactly as declared.
pub const LIBRARIES: &[(&str, &str)] = &[
    ("PUBLIC", "bf::dependencies::openimageio"),
    ("PUBLIC", "bf::dependencies::optional::tbb"),
    ("PUBLIC", "bf::dependencies::optional::embree"),
    ("PUBLIC", "bf::dependencies::optional::openpgl"),
    ("PUBLIC", "bf::dependencies::optional::openvdb"),
    ("PRIVATE", "bf::dependencies::opencolorio"),
    ("PRIVATE", "bf::dependencies::zstd"),
    ("PRIVATE", "bf::dependencies::openexr"),
];
pub const HEADERS: &[&str] = &[
    "algorithm.h","aligned_malloc.h","args.h","array.h","atomic.h","boundbox.h",
    "cache_limiter.h","color.h","colorspace.h","concurrent_set.h",
    "concurrent_vector.h","debug.h","defines.h","deque.h","disjoint_set.h",
    "guarded_allocator.h","guiding.h","half.h","hash.h","ies.h","image.h",
    "image_impl.h","image_maketx.h","image_metadata.h","implicit_sharing.h",
    "list.h","log.h","map.h","math.h","math_base.h","math_cdf.h","math_fast.h",
    "math_intersect.h","math_float2.h","math_float3.h","math_float4.h",
    "math_float8.h","math_int2.h","math_int3.h","math_int4.h","math_int8.h",
    "math_dual.h","math_float3x3.h","math_quaternion.h",
    "math_spherical_harmonics.h","md5.h","murmurhash.h","nanovdb.h",
    "openimagedenoise.h","openvdb.h","optimization.h","param.h","path.h",
    "profiling.h","progress.h","projection.h","projection_inverse.h","queue.h",
    "random_access_iterator_mixin.h","rect.h","scoped_defer.h","set.h","simd.h",
    "semaphore.h","stack_allocator.h","static_assert.h","stats.h","string.h",
    "system.h","task.h","task_limiter.h","tbb.h","thread.h","time.h",
    "transform.h","types.h","types_base.h","types_float2.h","types_float3.h",
    "types_float4.h","types_float8.h","types_gpu_compressed.h","types_image.h",
    "types_int2.h","types_int3.h","types_int4.h","types_int8.h","types_normal.h",
    "types_spectrum.h","types_spherical_harmonics.h","types_rgbe.h",
    "types_uchar2.h","types_uchar3.h","types_uchar4.h","types_uint2.h",
    "types_uint3.h","types_uint4.h","types_ushort4.h","types_dual.h",
    "types_float3x3.h","types_quaternion.h","unique_ptr.h",
    "unique_ptr_vector.h","vector.h","version.h","windows.h","xml.h",
];
pub const LIBRARY_NAME: &str = "cycles_util";
/// transform_avx2.cpp gets CYCLES_AVX2_FLAGS when CXX_HAS_AVX2.
pub const AVX2_SOURCE: &str = "transform_avx2.cpp";
/// OpenVDB+MSVC-clang workaround: -fno-delayed-template-parsing on openvdb.cpp.
pub const OPENVDB_MSVC_CLANG_FLAG: &str = "-fno-delayed-template-parsing";
/// WIN32 without USD_OVERRIDE_OPENCOLORIO defines OpenColorIO_SKIP_IMPORTS.
pub const WIN32_DEFINE: &str = "OpenColorIO_SKIP_IMPORTS";
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn lists() {
        assert_eq!(SOURCES.len(), 25);
        assert_eq!(HEADERS.len(), 107);
        assert_eq!(LIBRARIES.len(), 8);
        assert!(HEADERS.contains(&"half.h"));
    }
}
