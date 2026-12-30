// Errors as JSON `{ error: { code, message, fields? } }`. Never a stack trace or a database message in an answer.
import type { ErrorRequestHandler, Request } from 'express';
import type { z } from 'zod';

export class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
    /** For validation errors: field path -> what's wrong. */
    readonly fields?: Record<string, string>,
  ) {
    super(message);
  }
}

/** Validates a request body; a 400 `invalid` error lists every bad field. */
export function parseBody<S extends z.ZodType>(schema: S, body: unknown): z.infer<S> {
  const result = schema.safeParse(body);
  if (result.success) return result.data;
  const fields: Record<string, string> = {};
  for (const issue of result.error.issues) {
    const key = issue.path.join('.') || '_';
    fields[key] ??= issue.message;
  }
  throw new HttpError(400, 'invalid', 'Some fields are not valid', fields);
}

/** What is sent, as it comes, for what is not read as JSON by the site's own reader. */
export async function bytesOf(req: Request, most: number): Promise<Buffer> {
  const parts: Buffer[] = [];
  let size = 0;
  // (Read to its end and not kept, where it is too large: a line cut short tells the sender nothing.)
  for await (const p of req as AsyncIterable<Buffer>) if ((size += p.length) <= most) parts.push(p);
  if (size > most) throw new HttpError(413, 'too_large', 'Request too large');
  return Buffer.concat(parts);
}

export const errorHandler: ErrorRequestHandler = (err, _req, res, _next) => {
  if (err instanceof HttpError) {
    const body: { code: string; message: string; fields?: Record<string, string> } = { code: err.code, message: err.message };
    if (err.fields) body.fields = err.fields;
    res.status(err.status).json({ error: body });
    return;
  }
  // body-parser's errors (bad JSON, too large) carry their own 4xx status
  const status = typeof err?.status === 'number' && err.status >= 400 && err.status < 500 ? err.status : 500;
  if (status === 500) console.error('[server]', err);
  const error =
    status === 500
      ? { code: 'server_error', message: 'Something went wrong' }
      : status === 404
        ? { code: 'not_found', message: 'Not found' } // a missing static file
        : status === 413
          ? { code: 'too_large', message: 'Request too large' }
          : { code: 'bad_request', message: 'Bad request' };
  res.status(status).json({ error });
};
