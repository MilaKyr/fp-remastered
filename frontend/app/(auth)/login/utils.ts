/**
 * Cleans query params from callback URL, login required or token
 */
export function cleanSearchParams(searchParams: string): string {
    const params = new URLSearchParams(searchParams)
    params.delete("callbackUrl");
    params.delete("login_required");
    params.delete("token");
    return params.toString()
}

