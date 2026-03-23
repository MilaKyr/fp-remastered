// Unauthorisation error, 401
export class UnauthorisedError extends Error { };
// Not found error, 404
export class ResourceNotFoundError extends Error { };
// Server error, 5XX
export class ServerError extends Error { };
// Conflic error, 409
export class ConflictError extends Error { };