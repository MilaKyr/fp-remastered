import { ApiGdprProfile } from "../profiles/types";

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

export interface SharedClaimStructure {
  id: number,
  value: string,
  optional: boolean
}

export interface SharedProfileAddressClaim {
  id: number,
  optional: boolean,
  value: SharedProfileAddress
}

export interface SharedProfileAddress {
  country?: string;
  city?: string;
  street?: string;
  street_number?: string;
}


