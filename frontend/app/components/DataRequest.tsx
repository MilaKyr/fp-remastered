import { Button, Fieldset, Group, useComputedColorScheme } from "@mantine/core"
import { useDisclosure } from "@mantine/hooks";
import { requesAlltData as requestDataApi, requestProfiles as requestProfilesApi, requestConsents as requestsConsentsApi, GdprData } from "../(auth)/utils";
import { decryptGdprProfile, decryptGdprProfiles } from "../actions/crypto";
import { ApiGdprProfile } from '@/app/components/profiles/types';
import React from "react";

export const DataRequest = () => {
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    const [isLoadingAll, setAllDataLoading] = React.useState(false);
    const [isLoadingProfilesl, setProfilesLoading] = React.useState(false);
    const [isLoadingConsents, setConsentsLoading] = React.useState(false);

    const requestAllData = async () => {
        setAllDataLoading(true);
        let data = await requestDataApi();
        for (var i = 0; i < data.consents.length; i++) {
            const decrypted = await decryptGdprProfile(data.consents[i].originalProfile);
            if (decrypted) {
                data.consents[i].originalProfile = decrypted;
            }
        }
        const descryptedProfiles = await decryptGdprProfiles(data.profiles);
        if (descryptedProfiles) {
            data.profiles = descryptedProfiles;
        }
        const file = new Blob([JSON.stringify(data, null, 2)], {
            type: 'application/json',
        });
        onDownload(file);
        setAllDataLoading(false);
    }

    const requestProfiles = async () => {
        setProfilesLoading(true);
        try {
            let data = await requestProfilesApi();
            const decrypted = await decryptGdprProfiles(data);
            if (decrypted) {
                const file = new Blob([JSON.stringify(data, null, 2)], {
                    type: 'application/json',
                });
                onDownload(file);
            }

        } finally {
            setProfilesLoading(false);
        }
    }

    const requestConsents = async () => {
        setConsentsLoading(true);
        let data = await requestsConsentsApi();
        for (var i = 0; i < data.length; i++) {
            const decrypted = await decryptGdprProfile(data[i].originalProfile);
            if (decrypted) {
                data[i].originalProfile = decrypted;
            }
            const file = new Blob([JSON.stringify(data, null, 2)], {
                type: 'application/json',
            });
            onDownload(file);
        }

        setConsentsLoading(false);
    }

    const onDownload = (file: Blob) => {
        const link = document.createElement("a");
        const fileUrl = URL.createObjectURL(file);
        link.download = "GDPR_data.json";
        link.href = fileUrl;
        link.click();
        URL.revokeObjectURL(fileUrl)
    };

    return (
        <Fieldset legend="Request your data"
            styles={{
                root: { borderColor: '#228be6' },
                legend: { color: computedColorScheme === "light" ? '#1c7ed6' : '#4dabf7' },
            }}>
            <Group justify="space-between">
                <Button loading={isLoadingAll} onClick={requestAllData} variant="filled" autoContrast>All data</Button>
                <Button loading={isLoadingConsents} onClick={requestConsents} variant="outline" autoContrast>Consents</Button>
                <Button loading={isLoadingProfilesl} onClick={requestProfiles} variant="outline" autoContrast>Profiles</Button>
            </Group>
        </Fieldset>
    )
}