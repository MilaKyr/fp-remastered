interface CountryType {
  value: string,
  optional: boolean,
}

interface CityType {
  value: string,
  optional: boolean,
}

interface StreetType {
  value: string,
  optional: boolean,
}

interface BuildingNumberType {
  value: string,
  optional: boolean,
}

export interface SharedProfileAddress {
  country?: CountryType;
  city?: CityType;
  street?: StreetType;
  street_number?: BuildingNumberType;
}

export interface ProfileAddress {
  country: string | undefined;
  city: string | undefined;
  street: string | undefined;
  street_number: string | undefined;
}

export interface ProfileAddressClaim {
  id: number,
  value: ProfileAddress
}

export interface SharedProfileAddressClaim {
  id: number,
  value: SharedProfileAddress,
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



export interface ProfileDetail {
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
