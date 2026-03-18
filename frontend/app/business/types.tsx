export enum VerificationStatus {
    Verified = "Verified",
    Failed = "Failed",
    InReview = "InReview",
    Denied = "Denied",
}

export interface ClientCredentials {
    authMethod: string;
    secret?: string;
    key?: string;
    verificationStatus: VerificationStatus

}
export interface Client {
    id: string;
    logo: string;
    name: string;
}

export interface Scopes {
    name: string;
    purpose: string;
    optional: boolean; 
    key: number;
}