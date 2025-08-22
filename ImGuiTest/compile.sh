#!/bin/bash

set +xe

rm *.o

clang -c main.c -o main.o -I/usr/include -I/usr/include/cimgui
clang++ -c rlImGui.cpp -o rlImGui.o -I/usr/include/rlImGui -I/usr/include/
clang++ -c rlImGui_shim.cpp -o rlImGui_shim.o -I/usr/include/ 

clang++ main.o rlImGui.o rlImGui_shim.o -o app \
    -lraylib -lm -limgui -lcimgui
