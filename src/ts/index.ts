import error_codes from "../error_codes.json";

export type ErrorCodes = keyof typeof error_codes;

export default function errorMessage(error_code: ErrorCodes): string {
  return error_codes[error_code] ?? "ERROR CODE NOT FOUND";
}