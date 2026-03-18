export function cleanSearchParams(searchParams: string): string {
    const params = new URLSearchParams(searchParams)
    params.delete("callbackUrl");
    params.delete("login_required");
    params.delete("token");
    return params.toString()
}
