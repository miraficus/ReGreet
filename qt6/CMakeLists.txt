# SPDX-License-Identifier: GPL-3.0-or-later
cmake_minimum_required(VERSION 3.21)
project(regreet_miraficus_qt VERSION 0.1.0 LANGUAGES CXX)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
find_package(Qt6 6.5 REQUIRED COMPONENTS Core Gui Qml Quick QuickControls2)
qt_add_executable(regreet-miraficus-qt main.cpp)
qt_add_resources(regreet-miraficus-qt greeter_qml
    PREFIX "/"
    FILES qml/Main.qml
)
target_link_libraries(regreet-miraficus-qt PRIVATE Qt6::Core Qt6::Gui Qt6::Qml Qt6::Quick Qt6::QuickControls2)
include(GNUInstallDirs)
install(TARGETS regreet-miraficus-qt RUNTIME DESTINATION ${CMAKE_INSTALL_BINDIR})
