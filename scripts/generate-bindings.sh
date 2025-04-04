#!/usr/bin/env bash

cd rust

cargo run --features=uniffi/cli --bin uniffi-bindgen generate \
  --library target/aarch64-apple-ios/release/libpeer_storage.dylib \
  --out-dir ../bindings/aarch64-apple-ios \
  --language swift

mkdir ../bindings/aarch64-apple-ios/include

cp ../bindings/aarch64-apple-ios/PeerStorageFFI.modulemap ../bindings/aarch64-apple-ios/include/module.modulemap
cp ../bindings/aarch64-apple-ios/PeerStorageFFI.h ../bindings/aarch64-apple-ios/include/PeerStorageFFI.h

cargo run --features=uniffi/cli --bin uniffi-bindgen generate \
  --library target/aarch64-apple-ios-sim/release/libpeer_storage.dylib \
  --out-dir ../bindings/aarch64-apple-ios-sim \
  --language swift

mkdir ../bindings/aarch64-apple-ios-sim/include

cp ../bindings/aarch64-apple-ios-sim/PeerStorageFFI.modulemap ../bindings/aarch64-apple-ios-sim/include/module.modulemap
cp ../bindings/aarch64-apple-ios-sim/PeerStorageFFI.h ../bindings/aarch64-apple-ios-sim/include/PeerStorageFFI.h

cp ../bindings/aarch64-apple-ios/PeerStorage.swift ../ios/
