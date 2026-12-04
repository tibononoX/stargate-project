// Password recovery (the owner's request, 2026-12-04): a player who forgot their password asks for a link by
// email (POST /api/auth/forgot) and chooses a new one with it (POST /api/auth/reset). A link works once, for an
// hour; only a SHA-256 of its token is kept. The token comes after a # in the link (the page reads it), so it
// never reaches a server log or a Referer header.
import { randomBytes } from 'node:crypto';
import type { Mail } from '../mail/mailer.js';
import { hashToken } from './sessions.js';

export const RESET_TTL_MS = 60 * 60_000;
/** Links one account is sent in an hour at most, whoever asks: nobody floods a mailbox through the site. */
export const RESETS_PER_HOUR = 3;

export function newResetToken(): { token: string; tokenHash: string } {
  const token = randomBytes(32).toString('base64url');
  return { token, tokenHash: hashToken(token) };
}

export const resetLink = (publicUrl: string, token: string): string => `${publicUrl}/reset#${token}`;

export function recoveryMail(username: string, to: string, link: string): Mail {
  return {
    to,
    subject: 'Stargate: choose a new password',
    text: [
      `Hello ${username},`,
      '',
      'Someone, hopefully you, asked to reset the password of your Stargate account.',
      'To choose a new one, open this link within the hour:',
      '',
      link,
      '',
      "If you didn't ask, ignore this email: your password stays as it is, and the link expires by itself.",
      '',
      'Stargate',
    ].join('\n'),
  };
}
