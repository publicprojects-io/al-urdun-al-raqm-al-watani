# An alternative to the Makefile:
#   cmake -S . -B build/cmake && cmake --build build/cmake && ctest --test-dir build/cmake
cmake_minimum_required(VERSION 3.16)
project(al_urdun_al_raqm_al_watani LANGUAGES C)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)

add_library(al_urdun_al_raqm_al_watani STATIC src/al_urdun_al_raqm_al_watani.c)
target_include_directories(al_urdun_al_raqm_al_watani PUBLIC ${CMAKE_CURRENT_SOURCE_DIR}/include)
if(NOT MSVC)
  target_compile_options(al_urdun_al_raqm_al_watani PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
endif()

include(CTest)
if(BUILD_TESTING)
  add_executable(test_al_urdun_al_raqm_al_watani tests/test_al_urdun_al_raqm_al_watani.c)
  target_link_libraries(test_al_urdun_al_raqm_al_watani PRIVATE al_urdun_al_raqm_al_watani)
  if(NOT MSVC)
    target_compile_options(test_al_urdun_al_raqm_al_watani PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion)
  endif()
  add_test(NAME test_al_urdun_al_raqm_al_watani COMMAND test_al_urdun_al_raqm_al_watani)
endif()
