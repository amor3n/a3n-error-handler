# a3n-error-handler

A cross-language error-handling SDK for **Rust** and **TypeScript** that keeps frontend and backend error codes and messages synchronized through a shared JSON source of truth.

## Overview

In applications with separate frontend and backend implementations, maintaining consistent error codes and messages can become tedious. Changes made on one side must also be reflected on the other to avoid mismatched error handling.

`a3n-error-handler` addresses this by using a shared `error_codes.json` file as the source of truth.

Both Rust and TypeScript derive their error-code definitions from the same JSON structure, allowing both sides to use consistent application-level error identifiers and messages without relying on HTTP status codes as the sole error identifier.

## Features

- **Shared error definitions** — One JSON file maintains error codes and their corresponding messages.
- **Rust support** — Generates Rust error-code enums from the shared JSON definitions.
- **TypeScript support** — Derives TypeScript string-literal union types directly from JSON keys.
- **Consistent error messages** — Both implementations retrieve messages using the same error identifiers.
- **Centralized maintenance** — Add or modify an error definition in one place instead of maintaining separate definitions for each language.

## Project Structure

```text
a3n-error-handler/
├── src/
│   ├── rust/              # Rust support
│   ├── ts/                # TypeScript support
│   └── error_codes.json   # Shared source of truth
├── Cargo.toml
└── package.json
```

## Error Definitions

The `src/error_codes.json` file serves as the shared source of truth.

Example:

```json
{
  "Initial": "ERROR MESSAGE",
  "Sample": "ANOTHER ERROR MESSAGE"
}
```

The JSON property names represent error codes, while their values represent the corresponding error messages.

**Rust naming requirement:** The generator writes JSON keys directly as Rust enum variants. Use keys that are valid Rust identifiers, such as `Initial` or `Sample`. Keys containing spaces or hyphens, keys beginning with a number, and Rust keywords need to be converted or handled by the generator before they can be used as enum variants.

## Usage

### Installation
cargo add a3n-error-handler --git https://github.com/amor3n/a3n-error-handler

npm install github:amor3n/a3n-error-handler

### Rust

Rust error-code enums are generated from the shared JSON definitions.

Example:

```rust
let message = error_message(ErrorCodes::Sample);
```

### TypeScript

TypeScript derives its error-code type from the JSON keys. In the TypeScript source, the type can be defined as:

```typescript
import error_codes from "../error_codes.json";

export type ErrorCodes = keyof typeof error_codes;

export default (error_code: ErrorCodes): string =>
  error_codes[error_code] ?? "ERROR CODE NOT FOUND";
```

Example:

```typescript
const message = errorMessage("Sample");
```

Invalid error-code identifiers are rejected by TypeScript's type checking when the type is used.

## Generation

The Rust enum generator can be invoked directly through Cargo:

```bash
cargo run
```

Or through the npm script:

```bash
npm run prop
```

`npm run prop` is a convenience wrapper for `cargo run`. TypeScript does not need a generation step because its error-code type is inferred directly from the JSON file.

## Purpose

The primary goal of this project is to eliminate duplicated error definitions between frontend and backend implementations.

By maintaining a common source of truth, both sides can share the same application-level error identifiers and messages, reducing inconsistencies and unnecessary back-and-forth changes.

## License

ISC

## HTTP Status Codes Reference

HTTP status codes describe the broad outcome of an HTTP request. Application-level error codes identify the specific error encountered by the application. This SDK manages application-level error identifiers; it does not replace HTTP status codes.

The list below is a quick reference. For the authoritative and latest registrations, see the [IANA HTTP Status Code Registry](https://www.iana.org/assignments/http-status-codes).

### 1xx – Informational

| Code | Name |
| --- | --- |
| 100 | Continue |
| 101 | Switching Protocols |
| 102 | Processing |
| 103 | Early Hints |
| 104 | Upload Resumption Supported (Temporary registration; expires November 13, 2027) |

### 2xx – Success

| Code | Name |
| --- | --- |
| 200 | OK |
| 201 | Created |
| 202 | Accepted |
| 203 | Non-Authoritative Information |
| 204 | No Content |
| 205 | Reset Content |
| 206 | Partial Content |
| 207 | Multi-Status |
| 208 | Already Reported |
| 226 | IM Used |

### 3xx – Redirection

| Code | Name |
| --- | --- |
| 300 | Multiple Choices |
| 301 | Moved Permanently |
| 302 | Found |
| 303 | See Other |
| 304 | Not Modified |
| 305 | Use Proxy (Deprecated) |
| 306 | Unused |
| 307 | Temporary Redirect |
| 308 | Permanent Redirect |

### 4xx – Client Errors

| Code | Name |
| --- | --- |
| 400 | Bad Request |
| 401 | Unauthorized |
| 402 | Payment Required |
| 403 | Forbidden |
| 404 | Not Found |
| 405 | Method Not Allowed |
| 406 | Not Acceptable |
| 407 | Proxy Authentication Required |
| 408 | Request Timeout |
| 409 | Conflict |
| 410 | Gone |
| 411 | Length Required |
| 412 | Precondition Failed |
| 413 | Content Too Large |
| 414 | URI Too Long |
| 415 | Unsupported Media Type |
| 416 | Range Not Satisfiable |
| 417 | Expectation Failed |
| 418 | Unused (historically known as "I'm a Teapot") |
| 421 | Misdirected Request |
| 422 | Unprocessable Content |
| 423 | Locked |
| 424 | Failed Dependency |
| 425 | Too Early |
| 426 | Upgrade Required |
| 428 | Precondition Required |
| 429 | Too Many Requests |
| 431 | Request Header Fields Too Large |
| 451 | Unavailable For Legal Reasons |

### 5xx – Server Errors

| Code | Name |
| --- | --- |
| 500 | Internal Server Error |
| 501 | Not Implemented |
| 502 | Bad Gateway |
| 503 | Service Unavailable |
| 504 | Gateway Timeout |
| 505 | HTTP Version Not Supported |
| 506 | Variant Also Negotiates |
| 507 | Insufficient Storage |
| 508 | Loop Detected |
| 510 | Not Extended (Obsoleted) |
| 511 | Network Authentication Required |