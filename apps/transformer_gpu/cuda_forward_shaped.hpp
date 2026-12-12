#pragma once
#include "cuda_forward_shaped.corelib.hpp"
#ifdef __CUDACC__
static cudaStream_t spiral_stream = 0;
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
__device__ void put_13(float * v0, unsigned int v1, float v2);
__device__ unsigned int dim_of_15(unsigned int * v0);
__device__ unsigned int kv_heads_of_17(unsigned int * v0);
__device__ unsigned int heads_of_18(unsigned int * v0);
__device__ unsigned int kv_dim_of_16(unsigned int * v0);
__device__ unsigned int q_at_19(unsigned int * v0);
__device__ unsigned int vocab_of_22(unsigned int * v0);
__device__ unsigned int rms_base_21(unsigned int * v0);
__device__ unsigned int layers_of_23(unsigned int * v0);
__device__ unsigned int wq_base_20(unsigned int * v0);
__device__ unsigned int wk_base_33(unsigned int * v0);
__device__ unsigned int wv_base_32(unsigned int * v0);
__device__ unsigned int wo_base_31(unsigned int * v0);
__device__ unsigned int ffn_rms_base_30(unsigned int * v0);
__device__ unsigned int w1_base_29(unsigned int * v0);
__device__ unsigned int hidden_of_34(unsigned int * v0);
__device__ unsigned int w2_base_28(unsigned int * v0);
__device__ unsigned int w3_base_27(unsigned int * v0);
__device__ unsigned int final_rms_base_26(unsigned int * v0);
__device__ unsigned int seq_of_35(unsigned int * v0);
__device__ unsigned int hs_of_36(unsigned int * v0);
__device__ unsigned int rope_base_25(unsigned int * v0);
__device__ float weight_37(unsigned int * v0, unsigned int v1);
__device__ unsigned int xb_at_38(unsigned int * v0);
__device__ float cell_40(float * v0, unsigned int v1);
__device__ float dot_39(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8);
__device__ float roped_24(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int logits_at_42(unsigned int * v0);
__device__ unsigned int kc_at_41(unsigned int * v0);
__device__ unsigned int cache_row_43(unsigned int * v0, unsigned int v1, unsigned int v2);
__device__ unsigned int vc_at_44(unsigned int * v0);
__device__ void qkv_lane_14(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int kv_mul_of_46(unsigned int * v0);
__device__ unsigned int toks_at_49(unsigned int * v0);
__device__ unsigned int saved_at_48(unsigned int * v0);
__device__ unsigned int att_at_47(unsigned int * v0);
__device__ float max_score_50(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ float exp_sum_51(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7);
__device__ float mix_52(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9);
__device__ void attn_lane_45(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ float dot_warp_54(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ float warp_sum_55(float v0);
__device__ unsigned int x_at_56();
__device__ void warp_add_53(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int hb_at_58(unsigned int * v0);
__device__ void ffn_warp_57(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ void cls_warp_59(unsigned int * v0, float * v1, unsigned int v2);
__device__ float sum_squares_61(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4);
__device__ float norm_row_60(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ unsigned int token_before_62(unsigned int * v0, float * v1, unsigned int v2);
__device__ unsigned int chunk_rows_63();
__device__ unsigned int argmax_range_64(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int am_at_65(unsigned int * v0);
__device__ unsigned int chunk_count_67(unsigned int * v0);
__device__ unsigned int reduce_chunks_66(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ float score_68(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ void stage_lane_12(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ void lane_body_11(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int dim_of_85(unsigned int * v0);
__device__ unsigned int kv_heads_of_87(unsigned int * v0);
__device__ unsigned int heads_of_88(unsigned int * v0);
__device__ unsigned int kv_dim_of_86(unsigned int * v0);
__device__ unsigned int q_at_89(unsigned int * v0);
__device__ unsigned int vocab_of_92(unsigned int * v0);
__device__ unsigned int rms_base_91(unsigned int * v0);
__device__ unsigned int layers_of_93(unsigned int * v0);
__device__ unsigned int wq_base_90(unsigned int * v0);
__device__ unsigned int wk_base_103(unsigned int * v0);
__device__ unsigned int wv_base_102(unsigned int * v0);
__device__ unsigned int wo_base_101(unsigned int * v0);
__device__ unsigned int ffn_rms_base_100(unsigned int * v0);
__device__ unsigned int w1_base_99(unsigned int * v0);
__device__ unsigned int hidden_of_104(unsigned int * v0);
__device__ unsigned int w2_base_98(unsigned int * v0);
__device__ unsigned int w3_base_97(unsigned int * v0);
__device__ unsigned int final_rms_base_96(unsigned int * v0);
__device__ unsigned int seq_of_105(unsigned int * v0);
__device__ unsigned int hs_of_106(unsigned int * v0);
__device__ unsigned int rope_base_95(unsigned int * v0);
__device__ unsigned int xb_at_107(unsigned int * v0);
__device__ float dot_108(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8);
__device__ float roped_94(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int logits_at_110(unsigned int * v0);
__device__ unsigned int kc_at_109(unsigned int * v0);
__device__ unsigned int cache_row_111(unsigned int * v0, unsigned int v1, unsigned int v2);
__device__ unsigned int vc_at_112(unsigned int * v0);
__device__ void qkv_lane_84(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int kv_mul_of_114(unsigned int * v0);
__device__ unsigned int toks_at_117(unsigned int * v0);
__device__ unsigned int saved_at_116(unsigned int * v0);
__device__ unsigned int att_at_115(unsigned int * v0);
__device__ float max_score_118(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ float exp_sum_119(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7);
__device__ float mix_120(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9);
__device__ void attn_lane_113(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ float dot_warp_122(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ void warp_add_121(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int hb_at_124(unsigned int * v0);
__device__ void ffn_warp_123(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ void cls_warp_125(unsigned int * v0, float * v1, unsigned int v2);
__device__ float sum_squares_127(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4);
__device__ float norm_row_126(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ unsigned int token_before_128(unsigned int * v0, float * v1, unsigned int v2);
__device__ unsigned int argmax_range_129(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int am_at_130(unsigned int * v0);
__device__ unsigned int chunk_count_132(unsigned int * v0);
__device__ unsigned int reduce_chunks_131(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ float score_133(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ void stage_lane_83(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ void lane_body_82(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int dim_of_149(unsigned int * v0);
__device__ unsigned int kv_heads_of_151(unsigned int * v0);
__device__ unsigned int heads_of_152(unsigned int * v0);
__device__ unsigned int kv_dim_of_150(unsigned int * v0);
__device__ unsigned int q_at_153(unsigned int * v0);
__device__ unsigned int vocab_of_156(unsigned int * v0);
__device__ unsigned int rms_base_155(unsigned int * v0);
__device__ unsigned int layers_of_157(unsigned int * v0);
__device__ unsigned int wq_base_154(unsigned int * v0);
__device__ unsigned int wk_base_167(unsigned int * v0);
__device__ unsigned int wv_base_166(unsigned int * v0);
__device__ unsigned int wo_base_165(unsigned int * v0);
__device__ unsigned int ffn_rms_base_164(unsigned int * v0);
__device__ unsigned int w1_base_163(unsigned int * v0);
__device__ unsigned int hidden_of_168(unsigned int * v0);
__device__ unsigned int w2_base_162(unsigned int * v0);
__device__ unsigned int w3_base_161(unsigned int * v0);
__device__ unsigned int final_rms_base_160(unsigned int * v0);
__device__ unsigned int seq_of_169(unsigned int * v0);
__device__ unsigned int hs_of_170(unsigned int * v0);
__device__ unsigned int rope_base_159(unsigned int * v0);
__device__ unsigned int xb_at_171(unsigned int * v0);
__device__ float dot_172(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7, float v8);
__device__ float roped_158(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int logits_at_174(unsigned int * v0);
__device__ unsigned int kc_at_173(unsigned int * v0);
__device__ unsigned int cache_row_175(unsigned int * v0, unsigned int v1, unsigned int v2);
__device__ unsigned int vc_at_176(unsigned int * v0);
__device__ void qkv_lane_148(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int kv_mul_of_178(unsigned int * v0);
__device__ unsigned int toks_at_181(unsigned int * v0);
__device__ unsigned int saved_at_180(unsigned int * v0);
__device__ unsigned int att_at_179(unsigned int * v0);
__device__ float max_score_182(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ float exp_sum_183(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, unsigned int v6, float v7);
__device__ float mix_184(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, float v5, float v6, unsigned int v7, unsigned int v8, float v9);
__device__ void attn_lane_177(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ float dot_warp_186(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, float v7);
__device__ void warp_add_185(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ unsigned int hb_at_188(unsigned int * v0);
__device__ void ffn_warp_187(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ void cls_warp_189(unsigned int * v0, float * v1, unsigned int v2);
__device__ float sum_squares_191(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, float v4);
__device__ float norm_row_190(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ unsigned int token_before_192(unsigned int * v0, float * v1, unsigned int v2);
__device__ unsigned int argmax_range_193(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4);
__device__ unsigned int am_at_194(unsigned int * v0);
__device__ unsigned int chunk_count_196(unsigned int * v0);
__device__ unsigned int reduce_chunks_195(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3);
__device__ float score_197(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, float v6);
__device__ void stage_lane_147(unsigned int * v0, float * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
__device__ void lane_body_146(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
#else
// Cuda host backend
unsigned int dim_of_3(unsigned int * v0);
unsigned int hidden_of_4(unsigned int * v0);
unsigned int layers_of_5(unsigned int * v0);
unsigned int vocab_of_6(unsigned int * v0);
unsigned int kv_heads_of_8(unsigned int * v0);
unsigned int heads_of_9(unsigned int * v0);
unsigned int kv_dim_of_7(unsigned int * v0);
void launch_10(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
void layer_loop_69(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7);
void pos_loop_2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4);
unsigned int word_70(unsigned int * v0, unsigned int v1);
unsigned int seq_of_71(unsigned int * v0);
void decode_1(float * v0, unsigned int * v1, unsigned int v2);
unsigned int dim_of_74(unsigned int * v0);
unsigned int hidden_of_75(unsigned int * v0);
unsigned int layers_of_76(unsigned int * v0);
unsigned int vocab_of_77(unsigned int * v0);
unsigned int kv_heads_of_79(unsigned int * v0);
unsigned int heads_of_80(unsigned int * v0);
unsigned int kv_dim_of_78(unsigned int * v0);
void launch_81(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
void layer_loop_134(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7);
void pos_loop_73(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4);
unsigned int seq_of_135(unsigned int * v0);
void decode_72(float * v0, unsigned int * v1, unsigned int v2);
unsigned int dim_of_138(unsigned int * v0);
unsigned int hidden_of_139(unsigned int * v0);
unsigned int layers_of_140(unsigned int * v0);
unsigned int vocab_of_141(unsigned int * v0);
unsigned int kv_heads_of_143(unsigned int * v0);
unsigned int heads_of_144(unsigned int * v0);
unsigned int kv_dim_of_142(unsigned int * v0);
void launch_145(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
void layer_loop_198(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5, unsigned int v6, unsigned int v7);
void pos_loop_137(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4);
unsigned int seq_of_199(unsigned int * v0);
void decode_136(float * v0, unsigned int * v1, unsigned int v2);
void dump_saved_from_200(float * v0, unsigned int v1, unsigned int v2, unsigned int v3);
void dump_tokens_from_201(float * v0, unsigned int v1, unsigned int v2, unsigned int v3);
void run_forward_0(unsigned int v0);
extern "C" __global__ void cuda_device_entry0(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
extern "C" __global__ void cuda_device_entry1(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
extern "C" __global__ void cuda_device_entry2(float * v0, unsigned int * v1, unsigned int v2, unsigned int v3, unsigned int v4, unsigned int v5);
#endif
#else
// Cpp host backend
#include <cstdio>
void cuda_host_entry0();
int spiral_cpp_main();
#endif
