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
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { logout, getUser, } from "@/app/(auth)/utils";
import { UserContext } from "@/app/contexts";
import { useRouter, useSearchParams } from "next/navigation";
import { OnboardingTour, OnboardingTourStep } from '@gfazioli/mantine-onboarding-tour';

const onboardingSteps: OnboardingTourStep[] = [
  {
    id: 'step-1',
    title: 'Profile tab',
    content: 'Here you can create, edit and delte profiles',
    focusRevealProps: {
      popoverProps: {
        position: "top",
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-2',
    title: 'Use this button to create new or random profile',
    content: 'You can create any number of profiles and use them during logins to other websites',
    focusRevealProps: {
      popoverProps: {
        position: "top",
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-3',
    title: 'All websites where you logged in with Noone profile will be listed here',
    focusRevealProps: {
      popoverProps: {
        hideDetached: false,
        position: "top",
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-4',
    title: 'You can increase the security of the application here!',
    content: 'Click on it! ',
    focusRevealProps: {
      popoverProps: {
        position: 'top',
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-5',
    title: 'You can change your personal data and set up avatar!',
    content: 'You can skip it, of course',
    focusRevealProps: {
      popoverProps: {
        position: 'top',
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-6',
    title: 'This is a security tab. We recommend to set it up',
    content: 'Click on it to increase the security level of your application.',
    focusRevealProps: {
      popoverProps: {
        position: 'top',
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
  {
    id: 'step-7',
    title: 'Set up 2-Factor Authentication',
    focusRevealProps: {
      popoverProps: {
        position: 'top',
        shadow: '0 0 16px 8px rgba(0, 0, 255, 1)',
      },
    },
  },
];


export default function DashboardLayout({ children }: { children: React.ReactNode }) {
  const router = useRouter();
  const searchParams = useSearchParams();
  const { width } = useViewportSize();
  const [user, setUser] = React.useState<DashboardUser | undefined>();
  const [isLoading, setLoading] = React.useState<boolean>(true);
  const [started, { open, close }] = useDisclosure(false);
  const [mobileOpened, { toggle: toggleMobile }] = useDisclosure();
  const [desktopOpened, { toggle: toggleDesktop }] = useDisclosure(true);

  React.useEffect(() => {
    async function decryptUser() {
      try {
        const user = await getUser();
        const decrypted = await decryptDashboardUser(user);
        if (decrypted) {
          setUser(decrypted);
          if (searchParams.get("onboarding") !== null) {
            open();
          }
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
      <UserContext.Provider value={user}>
        <section>



          <OnboardingTour
            tour={onboardingSteps}
            started={started}
            onOnboardingTourEnd={close}
            onOnboardingTourClose={close}
            maw={400}


          >

            <AppShell
              padding="md"
              header={{ height: 90 }}
              navbar={{
                width: 300,
                breakpoint: 'sm',
                collapsed: { mobile: !mobileOpened, desktop: !desktopOpened },
              }}
            >
              <header>
                <Header opened={mobileOpened} toggle={toggleMobile}/>
              </header>


              <Navbar started={started} user={user} onLogout={logoutUser} toggleBurger={toggleMobile}/>
              <AppShell.Main>
                <Container size={`${Math.min(100, 100 / (width / 500) + 50)}%`}>
                  <ScrollArea >
                    {children}
                  </ScrollArea>
                </Container>
              </AppShell.Main>
            </AppShell>
          </OnboardingTour>



        </section>
      </UserContext.Provider>
    )
}