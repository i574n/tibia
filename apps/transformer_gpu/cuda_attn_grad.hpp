#pragma once
#include "cuda_attn_grad.corelib.hpp"
#ifdef __CUDACC__
#include <cstdio>
#include <cstdlib>
#include <cstring>
#ifndef SPIRAL_ARENA_THREADS
#define SPIRAL_ARENA_THREADS 65536
#endif
#ifndef SPIRAL_ARENA_CHUNK
#define SPIRAL_ARENA_CHUNK (2ull << 20)
#endif
#define SPIRAL_ARENA_CHUNK_MAX (16ull << 20)
struct SpiralChunk { SpiralChunk * next; unsigned long long cap; unsigned long long pad; };
struct SpiralArena { SpiralChunk * first; SpiralChunk * current; unsigned int ordinal; unsigned long long base; unsigned long long top; unsigned long long high; };
__device__ SpiralArena spiral_arenas[SPIRAL_ARENA_THREADS];
__device__ char * spiral_arena_pool = nullptr;
__device__ unsigned long long spiral_arena_pool_bytes = 0;
__device__ unsigned long long spiral_arena_pool_top = 0;
__device__ inline void spiral_device_fail(const char * what, unsigned long long n) {
    printf("spiral: %s (%llu); raise the pool, SPIRAL_ARENA_CHUNK or SPIRAL_ARENA_THREADS, or cudaLimitMallocHeapSize\n", what, n);
#ifdef __CUDA_ARCH__
    __trap();
#else
    abort();
#endif
}
__device__ inline unsigned long long spiral_pool_take(unsigned long long bytes) {
#ifdef __CUDA_ARCH__
    return atomicAdd(&spiral_arena_pool_top, bytes);
#else
    unsigned long long at = spiral_arena_pool_top; spiral_arena_pool_top += bytes; return at;
#endif
}
__device__ inline SpiralChunk * spiral_chunk_new(unsigned long long need) {
    unsigned long long cap = need > SPIRAL_ARENA_CHUNK ? need : SPIRAL_ARENA_CHUNK;
    cap = (cap + 15ull) & ~15ull;
    if (cap > SPIRAL_ARENA_CHUNK_MAX) spiral_device_fail("one allocation is larger than the 16 MiB chunk limit at bytes", need);
    unsigned long long size = cap + sizeof(SpiralChunk);
    char * p;
    if (spiral_arena_pool != nullptr) {
        unsigned long long at = spiral_pool_take(size);
        if (at + size > spiral_arena_pool_bytes) spiral_device_fail("the arena pool is exhausted at bytes", at + size);
        p = spiral_arena_pool + at;
    } else {
        p = (char *)malloc(size);
        if (p == nullptr) spiral_device_fail("the device heap cannot hold one arena chunk of bytes", size);
    }
    SpiralChunk * c = (SpiralChunk *)p;
    c->next = nullptr; c->cap = cap; c->pad = 0;
    return c;
}
__device__ inline char * spiral_chunk_data(SpiralChunk * c) { return (char *)c + sizeof(SpiralChunk); }
__device__ inline unsigned long long spiral_thread_id() {
    unsigned long long block = ((unsigned long long)blockIdx.z * gridDim.y + blockIdx.y) * gridDim.x + blockIdx.x;
    return block * blockDim.x * blockDim.y * blockDim.z + ((unsigned long long)threadIdx.z * blockDim.y + threadIdx.y) * blockDim.x + threadIdx.x;
}
__device__ inline SpiralArena * spiral_arena() {
    unsigned long long id = spiral_thread_id();
    if (id >= SPIRAL_ARENA_THREADS) spiral_device_fail("thread id past SPIRAL_ARENA_THREADS", id);
    SpiralArena * a = &spiral_arenas[id];
    if (a->first == nullptr) { a->first = a->current = spiral_chunk_new(0); a->ordinal = 0; a->base = 0; a->top = 0; }
    return a;
}
__device__ inline void spiral_arena_enter() {
    unsigned long long id = spiral_thread_id();
    if (id < SPIRAL_ARENA_THREADS) { SpiralArena * a = &spiral_arenas[id]; a->current = a->first; a->ordinal = 0; a->base = 0; a->top = 0; a->high = 0; }
}
__device__ inline void * spiral_device_alloc(unsigned long long bytes) {
    SpiralArena * a = spiral_arena();
    unsigned long long at = (a->top + 15ull) & ~15ull;
    if (at + bytes > a->current->cap) {
        SpiralChunk * next = a->current->next;
        if (next == nullptr || next->cap < bytes) { SpiralChunk * fresh = spiral_chunk_new(bytes); fresh->next = next; a->current->next = fresh; next = fresh; }
        a->base += a->current->cap; a->current = next; a->ordinal += 1; at = 0;
    }
    a->top = at + bytes;
    if (a->base + a->top > a->high) a->high = a->base + a->top;
    void * p = spiral_chunk_data(a->current) + at;
    memset(p, 0, bytes);
    return p;
}
__device__ inline unsigned int spiral_arena_mark() { SpiralArena * a = spiral_arena(); return (a->ordinal << 24) | (unsigned int)a->top; }
__device__ inline void spiral_arena_release(unsigned int mark) {
    SpiralArena * a = spiral_arena();
    unsigned int ordinal = mark >> 24;
    SpiralChunk * c = a->first; unsigned long long base = 0;
    for (unsigned int i = 0; i < ordinal; ++i) { base += c->cap; c = c->next; }
    a->current = c; a->ordinal = ordinal; a->base = base; a->top = mark & 0xFFFFFFu;
}
__device__ inline unsigned long long spiral_arena_high_water() { return spiral_arena()->high; }
struct Tuple0;
struct Tuple0 {
    float * v0;
    float * v1;
    float * v2;
    float * v3;
    float * v4;
    float * v5;
    float * v6;
    __host__ __device__ Tuple0() = default;
    __host__ __device__ Tuple0(float * t0, float * t1, float * t2, float * t3, float * t4, float * t5, float * t6) : v0(t0), v1(t1), v2(t2), v3(t3), v4(t4), v5(t5), v6(t6) {}
};
#ifdef __CUDA_ARCH__
// Cuda device backend
__device__ float cell_8(float * v0, unsigned int v1);
__device__ void put_9(float * v0, unsigned int v1, float v2);
__device__ void ds_fill_7(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7);
__device__ float inverse_root_10(unsigned int v0);
__device__ float dot_from_12(float * v0, unsigned int v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ void score_fill_11(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6, unsigned int v7);
__device__ void divide_fill_14(float * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4);
__device__ float row_max_15(float * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4);
__device__ float exp_fill_16(float * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4, float v5);
__device__ void softmax_row_13(float * v0, unsigned int v1, unsigned int v2);
__device__ void dp_fill_17(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6);
__device__ float inner_from_18(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5);
__device__ void row_lane_6(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8);
__device__ float dq_from_21(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ void dq_lane_20(float * v0, float * v1, float * v2, unsigned int v3, unsigned int v4);
__device__ float dk_from_24(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ float dv_from_25(float * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ void kv_lane_23(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, unsigned int v6, unsigned int v7);
#else
// Cuda host backend
void put_4(float * v0, unsigned int v1, float v2);
void fill_from_3(float * v0, unsigned int v1, unsigned int v2, unsigned int v3);
Tuple0 inputs_2(unsigned int v0, unsigned int v1);
void launch_rows_5(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8);
void launch_dq_19(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, unsigned int v8, unsigned int v9);
void launch_kv_22(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, float * v8, unsigned int v9, unsigned int v10);
void twin_26(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8);
float worst_from_27(float * v0, float * v1, unsigned int v2, unsigned int v3, float v4);
float check_shape_1(unsigned int v0, unsigned int v1);
void run_checks_0();
extern "C" __global__ void cuda_device_entry0(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, unsigned int v7, unsigned int v8);
extern "C" __global__ void cuda_device_entry1(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, unsigned int v8, unsigned int v9);
extern "C" __global__ void cuda_device_entry2(float * v0, float * v1, float * v2, float * v3, float * v4, float * v5, float * v6, float * v7, float * v8, unsigned int v9, unsigned int v10);
#endif
#else
// Cpp host backend
#include <cstdio>
void cuda_host_entry0();
int spiral_cpp_main();
#endif
