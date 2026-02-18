import React from "react";
import { DashboardUser } from "./components/dashboard/types";

const UserContext = React.createContext<DashboardUser | null>(null);

export { UserContext };