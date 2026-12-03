// Errors as JSON `{ error: { code, message } }`. Never a stack trace in an answer.
import type { ErrorRequestHandler } from 'express';

export class HttpError extends Error {
  constructor(
    readonly status: number,
    readonly code: string,
    message: string,
  ) {
    super(message);
  }
}

export const errorHandler: ErrorRequestHandler = (err, _req, res, _next) => {
  if (err instanceof HttpError) {
    res.status(err.status).json({ error: { code: err.code, message: err.message } });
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
        : { code: 'bad_request', message: 'Bad request' };
  res.status(status).json({ error });
};
