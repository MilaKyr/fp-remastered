'use client';

import { AppShell, Container, ScrollArea } from "@mantine/core";
import Header from "@/app/components/dashboard/Header";
import Navbar from "@/app/components/dashboard/Navbar";
import { DashboardUser } from "@/app/components/dashboard/types";
import { useDisclosure } from "@mantine/hooks";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useViewportSize } from '@mantine/hooks';
import React from "react";
import { decryptDashboardUser } from "@/app/actions/crypto";
import { logout, getUser, UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/(auth)/utils";
import { UserContext } from "@/app/contexts";
import { useRouter } from "next/navigation";


export default function DashboardLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const [opened] = useDisclosure();
  const { width } = useViewportSize();
  const [user, setUser] = React.useState<DashboardUser | undefined>();
  const [isLoading, setLoading] = React.useState<boolean>(true);

  React.useEffect(() => {
    console.log("loading layout!");
    async function decryptUser() {
      try {
        const user = await getUser();
        console.log("user", user);
        const decrypted = await decryptDashboardUser(user);
console.log("decrypted", decrypted);
        if (decrypted) {
          setUser(decrypted);
        }
      } catch (error) {
        if (error instanceof UnauthorisedError) {
          router.replace(`/login?callbackUrl=/dashboard`);
        } else if (error instanceof ResourceNotFoundError) {
          router.replace("/notFound")
        } else if (error instanceof ServerError) {
          router.replace("/Error")
        }
      }

    }
    decryptUser();
    setLoading(false);
  }, [])

  const logoutUser = async () => {
    await logout();
    router.push("/");
  }


  if (isLoading) return (<section><LoadingOverlay /></section>)
  if (user)
    return (
      <section>
        <UserContext.Provider value={user}>
          <AppShell
            padding="md"
            header={{ height: 85 }}
            navbar={{
              width: 300,
              breakpoint: 'sm',
              collapsed: { mobile: !opened },
            }}
          >
            <Header />
            <Navbar user={user} onLogout={logoutUser} />
            <AppShell.Main>
              <Container size={`${Math.min(100, 100 / (width / 500) + 50)}%`}>
                <ScrollArea>
                  {children}
                </ScrollArea>
              </Container>
            </AppShell.Main>
          </AppShell>
        </UserContext.Provider>
      </section>
    )
}