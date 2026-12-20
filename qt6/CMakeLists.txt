# SPDX-License-Identifier: GPL-3.0-or-later
cmake_minimum_required(VERSION 3.21)
project(regreet_miraficus_qt VERSION 0.1.0 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
find_package(Qt6 6.5 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2)
set(CMAKE_AUTOMOC ON)
find_program(CARGO_EXECUTABLE cargo REQUIRED)
find_package(Threads REQUIRED)
# In the RPM archive the shared sources sit alongside qt6/CMakeLists.txt.
if(EXISTS "${CMAKE_CURRENT_SOURCE_DIR}/backend/Cargo.toml")
    set(SHARED_ROOT "${CMAKE_CURRENT_SOURCE_DIR}")
else()
    get_filename_component(SHARED_ROOT "${CMAKE_CURRENT_SOURCE_DIR}/.." ABSOLUTE)
endif()
set(RUST_MANIFEST "${SHARED_ROOT}/backend/Cargo.toml")
set(RUST_TARGET_DIR "${CMAKE_CURRENT_BINARY_DIR}/rust-target")
set(RUST_LIBRARY "${RUST_TARGET_DIR}/release/libregreet_qt_backend.a")
add_custom_command(
    OUTPUT "${RUST_LIBRARY}"
    COMMAND "${CARGO_EXECUTABLE}" build --release --manifest-path "${RUST_MANIFEST}" --target-dir "${RUST_TARGET_DIR}"
    DEPENDS "${RUST_MANIFEST}" "${SHARED_ROOT}/backend/src/lib.rs"
            "${SHARED_ROOT}/src/demo.rs" "${SHARED_ROOT}/src/sysutil.rs"
            "${SHARED_ROOT}/src/sysutil/accounts_service.rs"
    VERBATIM
)
add_custom_target(regreet-rust-backend DEPENDS "${RUST_LIBRARY}")
qt_add_executable(regreet-miraficus-qt main.cpp)
add_dependencies(regreet-miraficus-qt regreet-rust-backend)
qt_add_resources(regreet-miraficus-qt greeter_qml
    PREFIX "/"
    FILES qml/Main.qml
)
target_link_libraries(regreet-miraficus-qt PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2
    "${RUST_LIBRARY}" Threads::Threads ${CMAKE_DL_LIBS} m rt util)
include(GNUInstallDirs)
install(TARGETS regreet-miraficus-qt RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
