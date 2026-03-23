import { ApiProfile } from "@/app/components/types";

/**
 * Cleans search parameters from prompt value
 * @param searchParams query parameters
 * @returns search parameters as a string
 */
export function cleanSearchParams(searchParams: string): string {
    const params = new URLSearchParams(searchParams)
    params.delete("prompt");
    return params.toString()
}

/**
 * Checks every key in a profile object against required claims
 * @param profile profile
 * @param required list of required claims
 * @returns boolean indicator if at least one claim is missing
 */
export function isMissing(profile: ApiProfile, required: string[]) {
    let hasMissing = false;
    type Key = keyof typeof profile;
    const availableProps = new Set(Object.keys(profile));
    for (let i = 0; i < required.length; i++) {
        const req = required[i];
        if (!availableProps.has(req) || profile[req as Key] === undefined) {
            hasMissing = true;
        }
    }
    return hasMissing;
}