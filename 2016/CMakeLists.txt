cmake_minimum_required(VERSION 3.25)
project(advent2016 LANGUAGES CXX)

if(NOT CMAKE_BUILD_TYPE AND NOT CMAKE_CONFIGURATION_TYPES)
  set(CMAKE_BUILD_TYPE Release)
endif()

set(CMAKE_CXX_STANDARD 20)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)
# clang-tidy reads the compile commands.
set(CMAKE_EXPORT_COMPILE_COMMANDS ON)

find_package(Threads REQUIRED)

file(GLOB sources CONFIGURE_DEPENDS src/*.cpp src/days/*.cpp)
list(REMOVE_ITEM sources ${CMAKE_CURRENT_SOURCE_DIR}/src/main.cpp)

add_library(days STATIC ${sources})
target_include_directories(days PUBLIC src)
target_compile_definitions(days PRIVATE ADVENT_ROOT="${CMAKE_CURRENT_SOURCE_DIR}")
target_compile_options(days PUBLIC -Wall -Wextra -Wpedantic -Wshadow -Wconversion)
target_link_libraries(days PUBLIC Threads::Threads)

add_executable(advent src/main.cpp)
target_link_libraries(advent PRIVATE days)

add_executable(examples_test tests/examples_test.cpp)
target_link_libraries(examples_test PRIVATE days)

enable_testing()
add_test(NAME examples COMMAND examples_test)
