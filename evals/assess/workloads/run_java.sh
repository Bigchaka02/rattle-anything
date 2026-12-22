#!/bin/sh
set -e
javac -d out src/main/java/com/example/compute/*.java
exec java -cp out com.example.compute.Bench
