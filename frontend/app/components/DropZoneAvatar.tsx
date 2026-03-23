import { ActionIcon, Avatar, Group, Stack } from "@mantine/core"
import { Dropzone, IMAGE_MIME_TYPE } from "@mantine/dropzone"
import { base64Image } from "./utils"
import { IconPhoto, IconUpload, IconX } from "@tabler/icons-react"
import React from "react"
import Resizer from "react-image-file-resizer";
import { UseFormReturnType } from "@mantine/form"

/**
 * Drop-zone component for avatar
 * @param form form to add the avatar into, optional
 * @param initial initial avatar, optional
 * @returns 
 */
export const UploadAvatar = (props: {
    form?: UseFormReturnType<any>,
    initial?: string
}
) => {
    // current avatar
    const [avatar, setAvatar] = React.useState<string | undefined>(props.initial);

    // removes avatar from form and state
    const removeAvatar = () => {
        props.form?.setValues({ "photo": "" });
        setAvatar(undefined);
    }

    /**
     * Accepts the file and resizes it to 54x54
     * @param file image
     * Tranforms the image into base64 string and adds to state and/or from
     */
    const acceptFile = async (file: File | null) => {
        if (file) {
            try {
                Resizer.imageFileResizer(file, 520, 520, "JPEG", 100, 0,
                    async (uri: string | File | Blob | ProgressEvent<FileReader>) => {
                        if (uri instanceof File) {
                            let buffer = await uri.arrayBuffer();
                            const imgBase64 = Buffer.from(buffer).toString("base64");
                            setAvatar(imgBase64);
                            props.form?.setValues({ "photo": imgBase64 });
                        }
                        return;
                    },
                    "file", 54, 54);
            } catch (err) {
                return;
            }
        }
    }

    return (
        <Group align="flex-start" gap={0}>
            <Dropzone
                role="button"
                multiple={false}
                w={70}
                h={70}
                p={0}
                m={0}
                radius={70}
                onDrop={(files) => acceptFile(files[0])}
                maxSize={5 * 1024 ** 2}
                accept={IMAGE_MIME_TYPE}
                key={props.form?.key('photo')}
            >
                {
                    avatar ? (
                        <Stack>
                            <Avatar
                                alt="Avatar"
                                w={70}
                                h={70}
                                src={base64Image(avatar)} />

                        </Stack>

                    ) : (
                        <>
                            <Group pt={17} align="center" justify="center" gap="lg" style={{ pointerEvents: 'none' }}>
                                <Dropzone.Accept>
                                    <IconUpload size={32} color="var(--mantine-color-blue-6)" stroke={1.5} aria-label="Icon upload" />
                                </Dropzone.Accept>

                                <Dropzone.Reject>
                                    <IconX size={32} color="var(--mantine-color-red-6)" stroke={1.5} aria-label="Icon reject" />
                                </Dropzone.Reject>

                                <Dropzone.Idle>
                                    <IconPhoto size={32} color="var(--mantine-color-dimmed)" stroke={1.5} aria-label="Icon photo" />
                                </Dropzone.Idle>
                            </Group>
                        </>
                    )
                }

            </Dropzone>
            <ActionIcon onClick={removeAvatar} variant="transparent">
                <IconX size={16} color="gray" aria-label="Icon close" />
            </ActionIcon>
        </Group>
    )
}