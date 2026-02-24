import { ApiProfile } from "@/app/components/profiles/types";

export interface ClientInfo {
  id: string,
  logo: string,
  name: string, 
}

export enum DashboardTab {
  Profiles = "profiles",
  Consents = "consents",
  History = "history",
  Settings = "settings"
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
