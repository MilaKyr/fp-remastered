export enum VerificationStatus {
    Verified = "Verified",
    Failed = "Failed",
    InReview = "InReview"
}


export interface ClientCredentials {
    id: string;
    authMethod: string;
    secret?: string;

}
export interface Client {
    logo: string;
    name: string;
    key: string;
    email: string;
    verificationStatus: VerificationStatus;
    credentials: ClientCredentials
}

export interface Scopes {
    name: string;
    purpose: string;
    optional: boolean; 
    key: number;
}