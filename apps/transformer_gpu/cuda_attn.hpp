#pragma once
#include "cuda_attn.corelib.hpp"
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
#ifdef __CUDA_ARCH__
// Cuda device backend
__device__ unsigned int word_8(unsigned int * v0, unsigned int v1);
__device__ unsigned int dim_of_9(unsigned int * v0);
__device__ unsigned int rms_base_7(unsigned int * v0);
__device__ unsigned int wq_base_6(unsigned int * v0);
__device__ unsigned int kv_dim_of_10(unsigned int * v0);
__device__ unsigned int hs_of_11(unsigned int * v0);
__device__ unsigned int rope_base_5(unsigned int * v0);
__device__ float weight_12(unsigned int * v0, unsigned int v1);
__device__ float row_dot_14(unsigned int * v0, unsigned int v1, unsigned int v2, float v3, unsigned int v4, unsigned int v5, float v6);
__device__ unsigned int emb_of_pos_15(unsigned int * v0, unsigned int v1);
__device__ float sum_squares_17(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3, float v4);
__device__ float inv_rms_16(unsigned int * v0, unsigned int v1);
__device__ float proj_13(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3);
__device__ float rope_at_4(unsigned int * v0, unsigned int v1, unsigned int v2, unsigned int v3);
__device__ unsigned int wk_base_21(unsigned int * v0);
__device__ float score_dot_20(unsigned int * v0, unsigned int v1, unsigned int v2, float v3);
__device__ float score_19(unsigned int * v0, unsigned int v1);
__device__ float att_of_18(unsigned int * v0, unsigned int v1);
__device__ unsigned int wv_base_23(unsigned int * v0);
__device__ float out_of_22(unsigned int * v0, unsigned int v1);
__device__ float lane_value_3(unsigned int * v0, unsigned int v1);
__device__ void lane_body_2(int * v0, unsigned int * v1, unsigned int v2);
#else
// Cuda host backend
void launch_1(int * v0, unsigned int * v1, unsigned int v2);
void run_attn_0(unsigned int v0);
extern "C" __global__ void cuda_device_entry0(int * v0, unsigned int * v1, unsigned int v2);
#endif
#else
// Cpp host backend
#include <cstdio>
void cuda_host_entry0();
int spiral_cpp_main();
#endif
