// How the server sends its emails: by SMTP (the settings are CapRover's: SMTP_HOST...), or, in development
// without SMTP_HOST, onto the server's console (follow the link from there). Tests give their own.
import { sendMail, type Mail, type SmtpSettings } from './smtp.js';

export type { Mail } from './smtp.js';

export type Mailer = { send(mail: Mail): Promise<void> };

export function smtpMailer(settings: SmtpSettings): Mailer {
  return { send: (mail) => sendMail(settings, mail) };
}

export function consoleMailer(log: (text: string) => void = console.log): Mailer {
  return {
    send: async (mail) => log(`[mail] not sent (no SMTP_HOST: development), to ${mail.to}: ${mail.subject}\n${mail.text}`),
  };
}
