"use client";

import React from "react";
import 'react-phone-number-input/style.css'
import 'dayjs/locale/en';
import { notFound, useRouter } from 'next/navigation';
import { UnauthorisedError, ResourceNotFoundError, ServerError } from "@/app/components/errorTypes";
import { getDashboard } from "@/app/(auth)/utils";
import { decryptProfiles } from '@/app/actions/crypto';
import { Dashboard as DashboardType } from "@/app/components/dashboard/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import Profiles from "@/app/components/profiles/Profiles";

export default function Home() {
  const router = useRouter();
  const [userData, setUserData] = React.useState<DashboardType | undefined>();
  const [isLoading, setIsLoading] = React.useState<boolean>(true);

  React.useEffect(() => {
    async function init() {
      try {
        let json = await getDashboard()
        if (!json) {
          notFound();
        }
        await decryptProfiles(json.profiles);
        setUserData(json);
        setIsLoading(false);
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
    init();

  }, [])

  if (isLoading && userData === undefined) return <LoadingOverlay />
  if (userData) return (<Profiles />)
}