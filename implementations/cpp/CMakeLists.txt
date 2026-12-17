cmake_minimum_required(VERSION 3.16)

project(al_urdun_al_raqm_al_watani
  VERSION 0.1.0
  DESCRIPTION "Validate the National Number of Jordan"
  HOMEPAGE_URL "https://github.com/publicprojects-io/al-urdun-al-raqm-al-watani/tree/main/implementations/cpp"
  LANGUAGES CXX)

include(GNUInstallDirs)

# The header-only library: link publicprojects::al_urdun_al_raqm_al_watani to get the include path and C++17.
add_library(al_urdun_al_raqm_al_watani INTERFACE)
add_library(publicprojects::al_urdun_al_raqm_al_watani ALIAS al_urdun_al_raqm_al_watani)
target_include_directories(al_urdun_al_raqm_al_watani INTERFACE
  $<BUILD_INTERFACE:${CMAKE_CURRENT_SOURCE_DIR}/include>
  $<INSTALL_INTERFACE:${CMAKE_INSTALL_INCLUDEDIR}>)
target_compile_features(al_urdun_al_raqm_al_watani INTERFACE cxx_std_17)

# cmake --install puts the header and a package configuration in place, so that
# find_package(al_urdun_al_raqm_al_watani CONFIG REQUIRED) provides publicprojects::al_urdun_al_raqm_al_watani.
install(TARGETS al_urdun_al_raqm_al_watani EXPORT al_urdun_al_raqm_al_watani-targets)
install(DIRECTORY include/ DESTINATION ${CMAKE_INSTALL_INCLUDEDIR})
install(EXPORT al_urdun_al_raqm_al_watani-targets
  FILE al_urdun_al_raqm_al_wataniConfig.cmake
  NAMESPACE publicprojects::
  DESTINATION ${CMAKE_INSTALL_LIBDIR}/cmake/al_urdun_al_raqm_al_watani)

# The tests build only when this is the top-level project, not when it is fetched by another.
if(CMAKE_SOURCE_DIR STREQUAL CMAKE_CURRENT_SOURCE_DIR)
  option(BUILD_TESTING "Build the tests" ON)
  if(BUILD_TESTING)
    enable_testing()
    add_executable(test_al_urdun_al_raqm_al_watani tests/test_al_urdun_al_raqm_al_watani.cpp tests/second_unit.cpp)
    target_link_libraries(test_al_urdun_al_raqm_al_watani PRIVATE publicprojects::al_urdun_al_raqm_al_watani)
    set_target_properties(test_al_urdun_al_raqm_al_watani PROPERTIES CXX_EXTENSIONS OFF)
    if(MSVC)
      target_compile_options(test_al_urdun_al_raqm_al_watani PRIVATE /W4 /WX /utf-8)
    else()
      target_compile_options(test_al_urdun_al_raqm_al_watani PRIVATE -Wall -Wextra -Wpedantic -Werror -Wconversion -Wsign-conversion -Wshadow)
    endif()
    add_test(NAME test_al_urdun_al_raqm_al_watani COMMAND test_al_urdun_al_raqm_al_watani)
  endif()
endif()
