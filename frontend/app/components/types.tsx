interface SharedProfileAddress {
  country?: string;
  city?: string;
  street?: string;
  street_number?: string;
}

interface ProfileAddress {
  country: string | undefined;
  city: string | undefined;
  street: string | undefined;
  street_number: string | undefined;
}

interface ProfileAddressClaim {
  id: number,
  value: ProfileAddress
}


interface ApiProfileClaim {
  id: number;
  value: string;
}

interface ApiSharedProfileClaim {
  id: number;
  value: string;
  optional: boolean
}

export interface SharedCompany {
    name: string;
    logo: string;
}

export interface ApiProfile {
  id: string;
  user_id: string;
  category: string | OtherCategory;
  username: ApiProfileClaim | null;
  title: ApiProfileClaim | null;
  name: ApiProfileClaim | null;
  surname: ApiProfileClaim | null;
  gender: ApiProfileClaim | null;
  photo: ApiProfileClaim | null;
  phone: ApiProfileClaim | null;
  email: ApiProfileClaim | null;
  date_of_birth:  ApiProfileClaim | null;
  address: ProfileAddressClaim | null;
  occupation: ApiProfileClaim | null;
  company: ApiProfileClaim | null;
  full?: boolean;
  sharedWith?: SharedCompany[]
}

export interface ApiGdprProfile {
  category: string | OtherCategory;
  username: string | null;
  title: string | null;
  name: string | null;
  surname: string | null;
  gender: string | null;
  photo: string | null;
  phone: string | null;
  email: string | null;
  date_of_birth:  string | null;
  address: ProfileAddress | null;
  occupation: string | null;
  company: string | null;
  sharedWith?: string[]
}

export interface SharedProfileDetailsType {
  username?: ApiSharedProfileClaim | null;
  title?: ApiSharedProfileClaim | null;
  name?: ApiSharedProfileClaim | null;
  surname?: ApiSharedProfileClaim | null;
  gender?: ApiSharedProfileClaim | null;
  photo?: ApiSharedProfileClaim | null;
  phone?: ApiSharedProfileClaim | null;
  email?: ApiSharedProfileClaim | null;
  date_of_birth?:  ApiSharedProfileClaim | null;
  address?: SharedProfileAddressClaim | null;
  occupation?: ApiSharedProfileClaim | null;
  company?: ApiSharedProfileClaim | null;
  offline_access?: ApiSharedProfileClaim | null;
  expiration_date?: ApiSharedProfileClaim | null;
}

interface ProfileDetail {
  id: number;
  value: string;
}

interface OtherCategory {
  Other: string;
}

export interface UploadProfile {
  category: string | OtherCategory;
  details: ProfileDetail[];
}


export interface FormValues {
    category: string;
    categoryOther: string;
    gender: string;
    username: string;
    email: string;
    title: string;
    name: string;
    surname: string;
    dateOfBirth: string;
    phone: string;
    addressCountry: string;
    addressCity: string;
    addressStreet: string;
    addressNumber: string;
    occupation: string;
    company: string;
    photo: string;
}

export interface ScopeIds {
    gender: number;
    username: number;
    email: number;
    title: number;
    name: number;
    surname: number;
    date_of_birth: number;
    phone: number;
    addressCountry: number;
    addressCity: number;
    addressStreet: number;
    addressNumber: number;
    occupation: number;
    company: number;
    photo: number;
    address: number;
    open_id: number;
    auth_time: number;
    offline_access: number;
}


export interface ApiGdprConsent {
    status: string;
    createdAt: number;
    expiresAt: number;
    shared_with: string;
    originalProfile: ApiGdprProfile;
    accessHistory: { date: string; count: number }[];
}

export interface Rp {
  id: string;
  name: string;
  logo: string;
}

export interface ConsentAPI {
  id: string;
  status: string;
  rp: Rp;
  createdAt: number;
  expiresAt: number;
  sharedProfileId: string;
  original_profile_id?: string;
}


export interface ConsentDetailAPI {
  id: string;
  status: string;
  rp: Rp;
  createdAt: number;
  expiresAt: number;
  accessHistory: { date: string; count: number }[];
  originalProfile: SharedProfileAPI;
}


export interface SharedProfileAPI {
  title: SharedClaimStructure,
  name: SharedClaimStructure,
  photo: SharedClaimStructure,
  gender: SharedClaimStructure,
  occupation: SharedClaimStructure,
  company: SharedClaimStructure,
  surname: SharedClaimStructure,
  email: SharedClaimStructure,
  username: SharedClaimStructure,
  date_of_birth: SharedClaimStructure,
  address: SharedProfileAddressClaim,
  phone: SharedClaimStructure
}

interface SharedClaimStructure {
  id: number,
  value: string,
  optional: boolean
}


interface SharedProfileAddressClaim {
  id: number,
  optional: boolean,
  value: SharedProfileAddress
}


interface ConsentClaim {
    scope_type_id: number,
    scope_type: string,
    value: string,
    original_value: string,
}

export interface newConsent {
    rp_id: string;
    profile_id: string;
    key?: string;
    scopes?: ConsentClaim[],
}


export interface ClientInfo {
  id: string,
  logo: string,
  name: string, 
}


export interface DashboardUser {
  id: string;
  email: string;
  last_authenticated: number[];
  photo: string | undefined;
  name: string | undefined;
  surname: string | undefined;
  username: string | undefined;
  otp_enabled: boolean;
}


export interface Dashboard {
  user: DashboardUser,
  profiles: ApiProfile[]
}


export interface GdprData {
  profiles: ApiGdprProfile[],
  consents: ApiGdprConsent[]

}

export interface ClaimStructure {
  id: number,
  purpose: string,
  optional: boolean
}


export interface ScopeIDs {
  photo: number,
  title: number,
  gender: number,
  name: number,
  surname: number,
  occupation: number,
  date_of_birth: number,
  company: number,
  username: number,
  email: number,
  address: number,
  phone: number,
  open_id: number,
  auth_time: number,
}

export interface ClientClaims {
  name: ClaimStructure,
  photo: ClaimStructure,
  gender: ClaimStructure,
  occupation: ClaimStructure,
  phone: ClaimStructure,
  company: ClaimStructure,
  surname: ClaimStructure,
  email: ClaimStructure,
  username: ClaimStructure,
  date_of_birth: ClaimStructure,
  address: ClaimStructure,
  title: ClaimStructure,
}


export interface Client {
  scopes: ClientClaims,
  rp: {
    id: string,
    name: string,
    logo: string,
    key: string
  }
}


export interface LoginAttempt {
  date: string,
  user_agent: string,
}


export interface LoginHistory {
  on: boolean,
  history?: LoginAttempt[]
}
