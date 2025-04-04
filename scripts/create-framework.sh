#!/usr/bin/env bash

rm -rf ios/PeerStorageFFI.xcframework

xcodebuild -create-xcframework \
  -library rust/target/aarch64-apple-ios/release/libpeer_storage.a \
  -headers bindings/aarch64-apple-ios/include \
  -library rust/target/aarch64-apple-ios-sim/release/libpeer_storage.a \
  -headers bindings/aarch64-apple-ios-sim/include \
  -output ios/PeerStorageFFI.xcframework
