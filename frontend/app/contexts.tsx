import React from "react";
import { DashboardUser } from "./components/dashboard/types";
import { Client } from "./business/types";


const UserContext = React.createContext<DashboardUser | null>(null);

const ClientContext = React.createContext<Client | null>(null);

export { UserContext, ClientContext };