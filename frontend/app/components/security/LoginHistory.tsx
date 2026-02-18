import { getLoginHistory, LoginAttempt, LoginHistory as LoginHistoryType, setLoginHistory } from "@/app/(auth)/utils";
import React from "react";
import { Switch, Table, Space, Button, Group, Pagination } from "@mantine/core";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useForm } from "@mantine/form";
import { notifications } from "@mantine/notifications";
import { useThrottledCallback } from '@tanstack/react-pacer'


function chunk<T>(array: T[], size: number): T[][] {
    if (!array.length) {
        return [];
    }
    const head = array.slice(0, size);
    const tail = array.slice(size);
    return [head, ...chunk(tail, size)];
}


const LoginHistory = () => {

    const [isLoading, setLoading] = React.useState(true);
    const [visibleHistory, setVisibleHistory] = React.useState<LoginAttempt[]>();
    const [loginHistory, setloginHistory] = React.useState<LoginHistoryType | undefined>();
    const [history, setHistory] = React.useState<LoginAttempt[][]>();
    const [buttonActive, setButtonActive] = React.useState(false);
    const [activePage, setPage] = React.useState(1);

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            on: false,
        }
    });

    React.useEffect(() => {
        async function init() {
            const login = await getLoginHistory();
            setloginHistory(login);
            if (login.history) {
                let chunked = chunk(login.history, 30);
                setHistory(chunked);
                setVisibleHistory(chunked[0]);

            }
            form.initialize({
                on: login.on
            });
            setLoading(false);
        }
        init();

    }, [])

    const submit = async (values: { on: boolean }) => {
        await setLoginHistory(values.on);
        notifications.show({
            color: 'green',
            title: 'Done!',
            message: 'You data has been updated',
        });
    }

    const submitThrottler = useThrottledCallback(async (values: { on: boolean }) => await submit(values), {
        // Dynamic wait time based on execution count
        wait: (throttler) => {
            return throttler.store.state.executionCount * 100 // Increase wait time with each execution
        },
        // Dynamic enabled state based on execution count
        enabled: (throttler) => {
            if (throttler.store.state.executionCount >= 10) {
                notifications.show({
                    color: 'red',
                    title: 'Too fast!',
                    message: 'You data has been updated',
                });
            }
            return throttler.store.state.executionCount < 10 // Disable after 50 executions
        }
    });


    const rows = visibleHistory?.map((element) => (
        <Table.Tr key={`${element.date}-${element.user_agent}`}>
            <Table.Td>{new Date(Date.parse(element.date)).toLocaleString()}</Table.Td>
            <Table.Td>{element.user_agent}</Table.Td>
        </Table.Tr>
    ));

    if (isLoading) return <LoadingOverlay />
    if (loginHistory) return (
        <>
            <Space h="xl" />
            <form onSubmit={form.onSubmit(submit)}>
                <Group gap={32}>
                    <Switch
                        labelPosition="left"
                        label={form.values.on ? "Login history" : "Login history"}
                        size="lg" onLabel="ON" offLabel="OFF"
                        key={form.key('on')}
                        {...form.getInputProps('on', { type: 'checkbox' })}
                        onChange={(event) => {
                            setButtonActive(!buttonActive);
                            form.setFieldValue("on", event.currentTarget.checked);
                        }}
                    />
                    <Space h="lg" />
                    <Button type="submit" variant="outline" disabled={!buttonActive} >Save</Button>
                </Group>
            </form>
            <Space h="xl" />

            {loginHistory.on &&
                <>
                    {history && history.length > 1 &&
                        <Group justify="flex-end">
                            <Pagination size={"xs"} total={history.length || 0} value={activePage} onChange={(value) => {
                                setPage(value);
                                setVisibleHistory(history![value - 1])
                            }} mt="sm" />
                        </Group>
                    }
                    <Table
                        withRowBorders={false} highlightOnHover
                        verticalSpacing="sm"
                    >
                        <Table.Thead>
                            <Table.Tr>
                                <Table.Th>Date</Table.Th>
                                <Table.Th>User agent</Table.Th>
                            </Table.Tr>
                        </Table.Thead>
                        <Table.Tbody>{rows}</Table.Tbody>
                    </Table>
                </>
            }


        </>
    )


}

export { LoginHistory };