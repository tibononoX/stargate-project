// Request bodies. Strings are trimmed before their length is checked; unknown fields are refused.
import {
  ADDRESS_LENGTH,
  PASSWORD_MAX,
  PASSWORD_MIN,
  PLANET_NAME_MAX,
  USERNAME_MAX,
  checkAddress,
  environmentSchema,
  isGuestLikeName,
  isPlanetColor,
} from '@stargate/shared';
import { z } from 'zod';

const color = z.string().refine(isPlanetColor, 'Use a CSS colour or gradient (rgb(), hsl(), #hex, linear-gradient()...)');

/** No control characters (they'd break the chat and the user list). */
const printable = (s: string) => !/[\u0000-\u001f\u007f]/.test(s);

const planetName = z
  .string()
  .trim()
  .min(1, 'Name your planet')
  .max(PLANET_NAME_MAX, `At most ${PLANET_NAME_MAX} characters`)
  .refine(printable, 'No control characters');

export const planetInput = z
  .strictObject({
    name: planetName,
    seed: z.number().int().min(-2_147_483_648).max(2_147_483_647),
    colors: z.strictObject({ front: color, mid: color, sky: color }),
    /** Optional: without one, the planet gets the environment derived from its seed and colours. */
    environment: environmentSchema.optional(),
    address: z.string().length(ADDRESS_LENGTH, `${ADDRESS_LENGTH} glyphs`),
    poo: z.number().int(),
    dialMode: z.enum(['earth', 'dhd']),
  })
  .superRefine((planet, ctx) => {
    const problems = checkAddress(planet.address, planet.poo);
    if (problems.length > 0) {
      const onPoo = problems.some((p) => p === 'unknown_poo' || p === 'exclusive_poo');
      ctx.addIssue({ code: 'custom', path: [onPoo ? 'poo' : 'address'], message: ADDRESS_MESSAGES[problems[0]!] });
    }
  });

const ADDRESS_MESSAGES: Record<string, string> = {
  length: `An address has ${ADDRESS_LENGTH} glyphs`,
  unknown_glyph: 'Unknown glyph',
  repeated_glyph: 'Each glyph can only be used once',
  exclusive_glyph: "Earth's and Abydos's glyphs can't be used",
  unknown_poo: 'Unknown point of origin',
  exclusive_poo: "Earth's and Abydos's points of origin can't be used",
  poo_in_address: "The point of origin can't be in the address",
};

const password = z
  .string()
  .min(PASSWORD_MIN, `At least ${PASSWORD_MIN} characters`)
  .max(PASSWORD_MAX, `At most ${PASSWORD_MAX} characters`);

export const signupInput = z.strictObject({
  username: z
    .string()
    .trim()
    .min(1, 'Choose a name')
    .max(USERNAME_MAX, `At most ${USERNAME_MAX} characters`)
    .refine(printable, 'No control characters')
    .refine((name) => !isGuestLikeName(name), 'Guest names are reserved'),
  email: z.string().trim().max(255).pipe(z.email('Not an email address')),
  password,
  planet: planetInput,
});

export const loginInput = z.strictObject({
  // Not checked as an email: two production accounts log in with something else.
  email: z.string().trim().min(1).max(255),
  password: z.string().min(1).max(PASSWORD_MAX),
});

/** POST /api/auth/forgot: the account's email (like login, not checked as one). */
export const forgotInput = z.strictObject({
  email: z.string().trim().min(1, 'Your email').max(255),
});

/** POST /api/auth/reset: the token from the emailed link and the new password. */
export const resetInput = z.strictObject({
  token: z.string().regex(/^[A-Za-z0-9_-]{16,128}$/, 'Not a recovery link'),
  password,
});

/** PUT /api/planets/:id: what the planet editor changes. */
export const planetLookInput = z.strictObject({
  seed: z.number().int().min(-2_147_483_648).max(2_147_483_647),
  colors: z.strictObject({ front: color, mid: color, sky: color }),
  environment: environmentSchema,
  /** A new name: an admin's own planet, or the super admin's doing (access.ts). */
  name: planetName.optional(),
  /** An iris or none: an admin's own planet, or the super admin's doing. */
  hasIris: z.boolean().optional(),
});

/** PUT /api/accounts/:id/role: the super admin makes an account an admin, or not. */
export const accountRoleInput = z.strictObject({ role: z.enum(['admin', 'user']) });

export type PlanetInput = z.infer<typeof planetInput>;
