#include "cuda_forward_shaped.hpp"
int spiral_cpp_main() {
    auto kernel = cuda_host_entry0;
    kernel();
    return 0;
}
int main() {
    int spiral_result = spiral_cpp_main();
    if (fflush(stdout) != 0 || ferror(stdout)) { return 1; }
    return spiral_result;
}
