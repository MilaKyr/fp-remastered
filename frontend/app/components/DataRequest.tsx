import { Button, Fieldset, Group, useComputedColorScheme } from "@mantine/core"
import { requesAlltData as requestDataApi, requestProfiles as requestProfilesApi, requestConsents as requestsConsentsApi } from "../(auth)/utils";
import { decryptGdprProfile, decryptGdprProfiles } from "../actions/crypto";
import React from "react";

/**
 * Component that renders data request filed in account settings
 */
export const DataRequest = () => {
    // current color theme
    const computedColorScheme = useComputedColorScheme('light', { getInitialValueInEffect: true });
    // indicator is 'Load all' button should be in loading state
    const [isLoadingAll, setAllDataLoading] = React.useState(false);
    // indicator is 'Load profiles' button should be in loading state
    const [isLoadingProfilesl, setProfilesLoading] = React.useState(false);
    // indicator is 'Load consents' button should be in loading state
    const [isLoadingConsents, setConsentsLoading] = React.useState(false);

    // requests all data from the backend and returns the file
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

    // requests profiles from the backend and returns the file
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
    // requests consents from the backend and returns the file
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

    /**
     * Creates and click the download button
     * @param file file to be downloaded 
     */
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