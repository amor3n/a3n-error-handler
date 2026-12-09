import error_codes from "../error_codes.json";

export type ErrorCodes = keyof typeof error_codes;

export default (error_code: ErrorCodes):string => error_codes[error_code] ?? "ERROR CODE NOT FOUND";
