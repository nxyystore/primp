export interface ClientOptions {
  /** `[username, password?]` for HTTP basic auth. */
  auth?: string[];
  /** Bearer token. */
  authBearer?: string;
  /** Query params merged into every request. */
  params?: Record<string, string>;
  /** Default headers (ignored when impersonation supplies its own). */
  headers?: Record<string, string>;
  /** Client-level cookies sent on every request. */
  cookies?: Record<string, string>;
  proxy?: string;
  timeout?: number;
  connectTimeout?: number;
  readTimeout?: number;
  dnsTimeout?: number;
  impersonate?: string;
  impersonateOs?: string;
  followRedirects?: boolean;
  maxRedirects?: number;
  verify?: boolean;
  caCertFile?: string;
  httpsOnly?: boolean;
  http2Only?: boolean;
  baseUrl?: string;
}

export interface RequestOptions {
  params?: Record<string, string>;
  headers?: Record<string, string>;
  cookies?: Record<string, string>;
  /** Raw body bytes. */
  content?: Buffer;
  /** Form body (object) or raw body (scalar). */
  data?: unknown;
  /** JSON body. */
  json?: unknown;
  /** Multipart files: field name -> file path. */
  files?: Record<string, string>;
  /** `[username, password?]` basic auth override. */
  auth?: string[];
  authBearer?: string;
  timeout?: number;
  readTimeout?: number;
  followRedirects?: boolean;
}

export class Response {
  readonly status: number;
  readonly url: string;
  readonly body: Buffer;
  readonly headers: Record<string, string>;
  readonly cookies: Record<string, string>;
  readonly encoding: string;
  /** Body decoded with the response charset. */
  text(): string;
  /** Body decoded as UTF-8, lossily. */
  textLossy(): string;
  /** Body parsed as JSON. */
  json(): unknown;
}

export class Client {
  constructor(options?: ClientOptions);

  baseUrl?: string;
  timeout?: number;
  readTimeout?: number;
  followRedirects?: boolean;
  headers?: Record<string, string>;
  params?: Record<string, string>;
  cookies?: Record<string, string>;
  auth?: string[];
  authBearer?: string;

  headersUpdate(headers?: Record<string, string>): void;
  getCookies(url: string): Record<string, string>;
  setCookiesForUrl(url: string, cookies?: Record<string, string>): void;

  request(method: string, url: string, options?: RequestOptions): Promise<Response>;
  get(url: string, options?: RequestOptions): Promise<Response>;
  head(url: string, options?: RequestOptions): Promise<Response>;
  options(url: string, options?: RequestOptions): Promise<Response>;
  delete(url: string, options?: RequestOptions): Promise<Response>;
  post(url: string, options?: RequestOptions): Promise<Response>;
  put(url: string, options?: RequestOptions): Promise<Response>;
  patch(url: string, options?: RequestOptions): Promise<Response>;
}

/** Blocking helpers that build a throwaway client. */
export function get(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export function head(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export function options(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
// `delete` is a reserved word, so it cannot be declared with the other verbs:
// `export function delete(...)` is a syntax error in a .d.ts. Declaring under an
// identifier and exporting it under the real name keeps the runtime export
// typed without breaking consumers.
declare function _delete(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export { _delete as delete };
export function post(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export function put(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export function patch(url: string, clientOptions?: ClientOptions, requestOptions?: RequestOptions): Response;
export function request(
  method: string,
  url: string,
  clientOptions?: ClientOptions,
  requestOptions?: RequestOptions
): Response;
