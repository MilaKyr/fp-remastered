'use client';

import { AppShell, ScrollArea } from "@mantine/core";
import Header from "@/app/components/dashboard/Header";
import Navbar from "@/app/components/client/dashboard/Navbar";
import { useDisclosure } from "@mantine/hooks";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import React from "react";
import {UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { logout } from "@/app/(auth)/utils";
import { ClientContext } from "@/app/contexts";
import { useRouter } from "next/navigation";
import { Client } from "../types";
import { getClientData } from "../requests";


/**
 * Layout for RP dashboard
 * @param children : children components to be rendered inside layout
 * @returns redners layout of the page
 */
export default function ClientDashboardLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const [opened, {toggle}] = useDisclosure();
  const [client, setClient] = React.useState<Client | undefined>();
  const [isLoading, setLoading] = React.useState<boolean>(false);

  React.useEffect(() => {
    async function init() {
      try {
        // get the current RP data
        const client = await getClientData();
        if (client) {
          setClient(client);
        }
      } catch (error) {
        if (error instanceof UnauthorisedError) {
          router.replace(`/business/login?callbackUrl=/business/dashboard`);
        } else if (error instanceof ResourceNotFoundError) {
          router.replace("/notFound")
        } else if (error instanceof ServerError) {
          router.replace("/Error")
        }
      } finally {
        setLoading(false);
      }
    }
    init();
  }, [])

  // logout RP
  const logoutClient = async () => {
    await logout();
    router.push("/");
  }


  if (isLoading) return (<section><LoadingOverlay /></section>)
    return (
      <section>
        <ClientContext.Provider value={client || null}>
          <AppShell
            padding="md"
            header={{ height: 90 }}
            navbar={{
              width: 300,
              breakpoint: 'sm',
              collapsed: { mobile: !opened },
            }}
          >
            <Header opened={opened} toggle={toggle}/>
            <Navbar client={client} onLogout={logoutClient} />
            <AppShell.Main>
                <ScrollArea>
                  {children}
                </ScrollArea>
            </AppShell.Main>
          </AppShell>
        </ClientContext.Provider>
      </section>
    )
}