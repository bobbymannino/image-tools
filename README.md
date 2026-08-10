# Image Tools

A small Rust image manipulation library that also compiles to WebAssembly.

## Functions

- `mirror` Mirror an image across the x, y or both axis
- `crop` Crop a rectangle of an image
- `isImageFile` Check if the file extension is supported

## Installation

```sh
npm i @bobbymannino/image-tools
```

## Usage

```ts
import init, { mirror } from "@bobbymannino/image-tools";

const inputImage: File = inputEl.files[0];
await init();
const mirroredImage = mirror(inputImage, true, true);
```
