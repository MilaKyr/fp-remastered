import { getSessionDuration, updateSessionDuration } from "@/app/(auth)/utils";
import { Button, Group, Space, Stack, NumberInput, Combobox, useCombobox, CheckIcon, InputBase } from "@mantine/core";
import { isInRange, useForm } from "@mantine/form";
import React from "react";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { notifications } from "@mantine/notifications";


const SESSION_DUR = ['5 min', '15 min', '30 min', '1 hour', '3 hours', 'Custom'];

const SessionTab = () => {
    const [showCustom, setShowCustom] = React.useState(false);
    const [defaultValue, setDefaultValue] = React.useState<string>('');
    const [isLoading, setLoading] = React.useState(true);
    const combobox = useCombobox({
        onDropdownClose: () => combobox.resetSelectedOption(),
        onDropdownOpen: (eventSource) => {
            if (eventSource === 'keyboard') {
                combobox.selectActiveOption();
            } else {
                combobox.updateSelectedOptionIndex('active');
            }
        },
    });

    React.useEffect(() => {
        async function setDuration() {
            const sessionDuration = await getSessionDuration();
            var h = Math.floor(sessionDuration.duration / 3600);
            var m = Math.floor(sessionDuration.duration % 3600 / 60);
            form.initialize({
                customHours: h,
                customMinutes: m
            });
            if (h == 0) {
                if (m === 5 || m === 15 || m === 30) {
                    setShowCustom(false);
                    let value = m === 5 ? '5 min' : m === 15 ? '15 min' : '30 min';
                    setDefaultValue(value);
                } else {
                    setShowCustom(true);
                    setDefaultValue('Custom');
                }
            } else if (m === 0) {
                if (h === 1 || h === 3) {
                    setShowCustom(false);
                    let value = h === 1 ? '1 hour' : '3 hours';
                    setDefaultValue(value);
                } else {
                    setShowCustom(true);
                    setDefaultValue('Custom');
                }
            } else {
                setShowCustom(true);
                setDefaultValue('Custom');
            }
        }
        setDuration();
        setLoading(false);
    }, [])

    const options = SESSION_DUR.map((item) => (
        <Combobox.Option value={item} key={item} active={item === defaultValue}>
            <Group gap="xs">
                {item === defaultValue && <CheckIcon size={12} />}
                <span>{item}</span>
            </Group>
        </Combobox.Option>
    ));

    const form = useForm({
        mode: "controlled",
        onSubmitPreventDefault: 'always',
        initialValues: {
            customMinutes: 15,
            customHours: 0,
        },
        validate: {
            customMinutes: isInRange({ min: 0, max: 59 }, "Minutes should be between 0 and 59"),
        }
    })

    const submit = async (values: { customMinutes: number, customHours: number }) => {
        const value = values.customHours * 3600 + values.customMinutes * 60;
        await updateSessionDuration(value);
        notifications.show({
            color: 'green',
            title: 'Done!',
            message: 'You data has been updated',
        });

    }
    if (isLoading) return <LoadingOverlay />
    return (
        <>
            <Space h="xl" />
            <form onSubmit={form.onSubmit(submit)}>
                <Stack w={"50%"}>
                    <Combobox

                        store={combobox}
                        resetSelectionOnOptionHover
                        onOptionSubmit={(val) => {
                            if (val === 'Custom') {
                                setShowCustom(true);
                                form.setValues({ customMinutes: 1, customHours: 0 });
                            } else {
                                setShowCustom(false);
                                if (val === '5 minutes') {
                                    form.setValues({ customMinutes: 5, customHours: 0 });
                                } else if (val === "15 min") {
                                    form.setValues({ customMinutes: 15, customHours: 0 });
                                } else if (val === "30 min") {
                                    form.setValues({ customMinutes: 30, customHours: 0 });
                                } else if (val === "1 hour") {
                                    form.setValues({ customHours: 1, customMinutes: 0 });
                                } else {
                                    form.setValues({ customHours: 3, customMinutes: 0 });
                                }
                            }
                            combobox.updateSelectedOptionIndex('active');
                            combobox.closeDropdown();
                            setDefaultValue(val);
                        }}
                    >
                        <Combobox.Target targetType="button">
                            <InputBase
                                component="button"
                                type="button"
                                label={"Session duration"}
                                description={"Select time after which you'll be automatically logged out"}
                                pointer
                                rightSection={<Combobox.Chevron />}
                                rightSectionPointerEvents="none"
                                onClick={() => combobox.toggleDropdown()}
                            >
                                {defaultValue}
                            </InputBase>
                        </Combobox.Target>

                        <Combobox.Dropdown>
                            <Combobox.Options>{options}</Combobox.Options>
                        </Combobox.Dropdown>
                    </Combobox>
                    {showCustom && (
                        <Group w={"100%"} gap={0} justify="space-between">
                            <NumberInput
                                w={"45%"}
                                placeholder="Hours"
                                suffix={form.values.customHours <= 1 ? " hour" : " hours"}
                                defaultValue={0}
                                allowNegative={false}
                                allowDecimal={false}
                                stepHoldDelay={500}
                                stepHoldInterval={100}
                                key={form.key('customHours')}
                                {...form.getInputProps('customHours')}
                                mb="md"
                                min={0}
                                max={300}
                            />
                            <NumberInput
                                w={"45%"}
                                placeholder="Minutes"
                                suffix={form.values.customMinutes == 1 ? " minute" : " minutes"}
                                allowNegative={false}
                                allowDecimal={false}
                                defaultValue={1}
                                stepHoldDelay={500}
                                stepHoldInterval={100}
                                key={form.key('customMinutes')}
                                {...form.getInputProps('customMinutes')}
                                mb="md"
                                min={0}
                                max={59}
                            />
                        </Group>
                    )}
                    <Group justify="flex-end">
                        <Button type="submit">Save</Button>
                    </Group>
                </Stack>
            </form>
        </>
    )
}

export { SessionTab };