// Verification status
export enum VerificationStatus {
    Verified = "Verified",
    Failed = "Failed",
    InReview = "InReview",
    Denied = "Denied",
}

// Client credentials
export interface ClientCredentials {
    authMethod: string;
    secret?: string;
    key?: string;
    verificationStatus: VerificationStatus

}

// Client basic information
export interface Client {
    id: string;
    logo: string;
    name: string;
}

// Requested scope
export interface Scopes {
    name: string;
    purpose: string;
    optional: boolean; 
    key: number;
}