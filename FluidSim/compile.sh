#!/bin/bash

set +xe

rm *.o

clang -c testing.c -o obj/testing.o -I/usr/include -I/usr/include/cimgui
clang++ -c rlImGui.cpp -o obj/rlImGui.o -I/usr/include/rlImGui -I/usr/include/
clang++ -c rlImGui_shim.cpp -o obj/rlImGui_shim.o -I/usr/include/ 

clang++ obj/testing.o obj/rlImGui.o obj/rlImGui_shim.o -o app \
    -lraylib -lm -limgui -lcimgui
