import React from "react";
import 'dayjs/locale/en';
import useSWR from "swr";
import dayjs from 'dayjs';
import {
  Text,
  Select, TextInput,
  Stack, Group,
  ActionIcon,
  BackgroundImage, FileButton,
  Center,
} from "@mantine/core";
import Resizer from "react-image-file-resizer";
import { IconAsterisk, IconAt, IconTrash, IconUpload } from '@tabler/icons-react';
import { DatePickerInput } from '@mantine/dates';
import 'react-international-phone/style.css';
import { PhoneInput } from 'react-international-phone';
import { getCountries } from "@yusifaliyevpro/countries";
import { useForm, matches, isNotEmpty } from '@mantine/form';
import { decryptProfile, encryptProfile } from "@/app/actions/crypto";
import { fetcher } from "@/app/fetcher";
import { createNewProfile, getProfile, updateProfile } from "@/app/(auth)/utils";
import { FormValues } from "@/app/components/profiles/types";
import LoadingOverlay from "@/app/components/LoadingOverlay";
import { useRouter } from "next/navigation";
import { base64Image } from "@/app/components/utils";

const titles = ['Mrs.', 'Mr.', 'Ms.', 'Dr.', 'Madam', 'Prof.'];

export function ProfileForm(props: {
  id?: string,
  required?: Set<string>,
  buttons: React.ReactElement,
  onSelect?: (id: string) => void
}) {
  const id = Math.floor(Math.random() * (11-1) + 1);
  const router = useRouter();
  const { data: categories, error, isLoading: loadingCategories } = useSWR("/api/config/profile_categories", fetcher);
  const [countries, setCountries] = React.useState<string[]>();
  const [profileImgShow, setProfileImgShow] = React.useState<string>('');
  const [profileImgDefault, setProfileImgDefault] = React.useState<boolean>(true);
  const [profileImg, setProfileImg] = React.useState<File>();
  const [defaultImg, seDefaultImg] = React.useState<{ file: File, url: string }>();
  const [isLoading, setLoading] = React.useState(true);


  React.useEffect(() => {
    async function init() {
      const independent = await getCountries({
        independent: true,
        fields: ["name", "flag", "idd"]
      });
      let countries_: string[] = [];
      independent?.forEach((country) => {
        countries_.push(country.name.common);
      });
      setCountries(countries_);
      initImg();
    }

    async function initImg() {

      const img = `/profile/${id}.png`;
      let blob = await fetch(img).then(r => r.blob());
      const file = new File([blob], "default_image");
      setProfileImg(file);
      seDefaultImg({ file: file, url: img });
      setProfileImgShow(img);
      setLoading(false);
    }

    async function setProfile(id: string) {
      let profile = await getProfile(id);
      let decrypted = await decryptProfile(profile);
      if (decrypted) {
        form.initialize({
          category: typeof (decrypted.category) === 'string' ? decrypted.category : '',
          categoryOther: '',
          username: decrypted.username?.value || '',
          gender: decrypted.gender?.value || '',
          email: decrypted.email?.value || '',
          title: decrypted.title?.value || '',
          name: decrypted.name?.value || '',
          surname: decrypted.surname?.value || '',
          dateOfBirth: dayjs(decrypted.date_of_birth?.value).toString() || '',
          phone: decrypted.phone?.value || '',
          addressCountry: decrypted.address?.value?.country || '',
          addressCity: decrypted.address?.value?.city || '',
          addressStreet: decrypted.address?.value?.street || '',
          addressNumber: decrypted.address?.value?.street_number || '',
          occupation: decrypted.occupation?.value || '',
          company: decrypted.company?.value || '',
        });
        if (decrypted.photo) {
          const base64Response = await fetch(base64Image(decrypted.photo.value));
          const blob = await base64Response.blob();
          var file = new File([blob], "photo");
          setProfileImg(file);
          setProfileImgShow(URL.createObjectURL(blob));
          setProfileImgDefault(false);
        } else {
          await initImg();
        }
        setLoading(false);
      } else {
        router.push("/login?callbackUrl=/dashboard");
      }
    }
    init();
    if (props.id) {
      setProfile(props.id);
    } else {
      initImg();
    }

  }, [])

  const deleteImage = () => {
    setProfileImgDefault(true);
    setProfileImgShow(defaultImg!.url);
    setProfileImg(defaultImg!.file);
  }

  const form = useForm({
    mode: "controlled",
    onSubmitPreventDefault: 'always',
    initialValues: {
      category: '',
      categoryOther: '',
      gender: '',
      username: '',
      email: '',
      title: '',
      name: '',
      surname: '',
      dateOfBirth: '',
      phone: '',
      addressCountry: '',
      addressCity: '',
      addressStreet: '',
      addressNumber: '',
      occupation: '',
      company: '',
    },
    clearInputErrorOnChange: true,
    validateInputOnChange: true,
    validate: {
      category: isNotEmpty("Cannot be empty"),
      email: matches(/^$|^[a-zA-Z0-9._%+-]+@[a-zA-Z0-9.-]+\.[a-zA-Z]{2,}$/, "Invalid email"),
      title: (value) => (props.required && props.required.has("title") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      name: (value) => (props.required && props.required.has("name") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      gender: (value) => (props.required && props.required.has("gender") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,

      username: (value) => (props.required && props.required.has("username") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      surname: (value) => (props.required && props.required.has("surname") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      dateOfBirth: (value) => (props.required && props.required.has("date_of_birth") && (!value || value === null)) ? "Cannot be empty" : dayjs(value) > dayjs().subtract(18, 'year') ? "You cannot be younger than 18, right? RIGHT???" : null,
      phone: (value) => (props.required && props.required.has("phone") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressCountry: (value) => (props.required && props.required.has("country") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressCity: (value) => (props.required && props.required.has("city") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressStreet: (value) => (props.required && props.required.has("street") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      addressNumber: (value) => (props.required && props.required.has("street_number") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      occupation: (value) => (props.required && props.required.has("occupation") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
      company: (value) => (props.required && props.required.has("company") && (!value || value.length == 0 || value === null)) ? "Cannot be empty" : null,
    }


  });


  const acceptFile = (file: File | null) => {
    if (file) {
      try {
        Resizer.imageFileResizer(file, 520, 520, "JPEG", 100, 0,
          (uri: string | File | Blob | ProgressEvent<FileReader>) => {
            if (uri instanceof File) {
              setProfileImg(uri);
              setProfileImgShow(URL.createObjectURL(uri));
              setProfileImgDefault(false);
            }
          },
          "file", 54, 54);
      } catch (err) {
      }
    }
  }


  const submit = async (values: FormValues) => {
    if (values.phone.startsWith("+") && values.phone.length <= 4) {
      values.phone = '';
    }
    if (props.id) {
      const profile = await encryptProfile(values, profileImg);
      if (profile) {
        await updateProfile(props.id, profile);
        if (props.onSelect) {
          props.onSelect(props.id);
        }
      }

    } else {
      const newProfile = await encryptProfile(values, profileImg);
      if (newProfile) {
        const id = await createNewProfile(newProfile);
        if (props.onSelect) {
          props.onSelect(id);
        }
      }
    }
  }


  if (isLoading || loadingCategories) return <LoadingOverlay />

  return (
    <form onSubmit={form.onSubmit(submit)}>
      <Stack gap={10}>
        <Select
          required
          label="Profile category"
          placeholder="Pick category"
          defaultValue="General"
          data={categories && [...new Set(categories), "My custom category"]}
          key={form.key('category')}
          {...form.getInputProps('category')}
        />

        {form.values.category === 'My custom category' ? (
          <TextInput
            required
            label="Your category"
            key={form.key('categoryOther')}
            {...form.getInputProps('categoryOther')}
            placeholder="My custom category"
          />) : null}


        <Group justify="space-between">

          <Stack>
            <TextInput
              required={props.required && props.required.has("username")}
              key={form.key('username')}
              {...form.getInputProps('username')}
              label="Username" />

            <TextInput
              required={props.required && props.required.has("email")}
              leftSection={<IconAt size={16} />}
              placeholder="Email"
              key={form.key('email')}
              {...form.getInputProps('email')}
              label="Email" />
          </Stack>

          <Stack>

            <BackgroundImage
              mih={138} miw={138}
              radius="lg"
              src={profileImgShow}
            >
              {props.required && props.required.has("photo") && (
                <Group mt={5} mr={5} justify="flex-end">
                  <IconAsterisk color="red" size={12} />
                </Group>
              )}

              <Center mt={100}>
                <Group w={'90%'} align="center" justify="space-between">
                  <FileButton onChange={acceptFile} accept="image/png,image/jpeg">
                    {(props) => <ActionIcon {...props} size="lg" variant="filled" color="gray"><IconUpload /></ActionIcon>}
                  </FileButton>

                  {!profileImgDefault ? (
                    <ActionIcon onClick={deleteImage} size="lg" variant="filled" color="gray"><IconTrash /></ActionIcon>

                  ) : null}
                </Group>
              </Center>
            </BackgroundImage>
          </Stack>

        </Group>



        <Group align="stretch" justify="space-between">
          <Select
            required={props.required && props.required.has("title")}
            w={"47%"}
            data={titles}
            key={form.key('title')}
            {...form.getInputProps('title')}
            label="Title" />

          <Select
            required={props.required && props.required.has("gender")}
            w={"47%"}
            data={["Male", "Female", "Non-binary"]}
            key={form.key('gender')}
            {...form.getInputProps('gender')}
            label="Gender" />

        </Group>

        <Group align="stretch" justify="space-between">
          <TextInput
            required={props.required && props.required.has("name")}
            key={form.key('name')}
            {...form.getInputProps('name')}
            label="Name" />

          <TextInput
            required={props.required && props.required.has("surname")}
            key={form.key('surname')}
            {...form.getInputProps('surname')}
            label="Surname" />
        </Group>




        {form.values.category === "Professional" && (
          <TextInput
            required={props.required && props.required.has("occupation")}
            key={form.key('occupation')}
            {...form.getInputProps('occupation')}
            label="Occupation" />
        )}

        {form.values.category === "Professional" && (
          <TextInput
            required={props.required && props.required.has("company")}
            key={form.key('company')}
            {...form.getInputProps('company')}
            label="Company" />
        )}

        <Group align="center" justify="space-between">
          <DatePickerInput

            required={props.required && props.required.has("date_of_birth")}
            w={"41%"}
            valueFormat="DD MMM, YYYY"
            clearable
            label="Date of birth"
            key={form.key('dateOfBirth')}
            {...form.getInputProps('dateOfBirth')}
            value={(form.values.dateOfBirth && form.values.dateOfBirth.length > 0) ? form.values.dateOfBirth : null}
            placeholder="Pick date"
          />

          <Stack pt={3} gap={1}>
            <Text size="sm">Phone number</Text>

            <PhoneInput
              required={props.required && props.required.has("phone")}
              inputStyle={{ backgroundColor: "#2e2e2e", borderColor: '#404040', color: "#c6c6c6" }}
              key={form.key('phone')}
              {...form.getInputProps('phone')}
              placeholder="Enter phone number" />


          </Stack>



        </Group>



        <Stack>
          <Text>Address</Text>
          <Group align="stretch" justify="space-between">
            <Select
              required={props.required && props.required.has("country")}
              w={"50%"}
              label="Country"
              searchable
              key={form.key('addressCountry')}
              {...form.getInputProps('addressCountry')}
              placeholder="Your country"
              data={countries} />

            <TextInput
              required={props.required && props.required.has("city")}
              w={"46%"}
              key={form.key('addressCity')}
              {...form.getInputProps('addressCity')}
              label="City" />
          </Group>

          <Group align="stretch" justify="space-between">
            <TextInput
              required={props.required && props.required.has("street")}
              w={'71%'}
              key={form.key('addressStreet')}
              {...form.getInputProps('addressStreet')}
              label="Street" />
            <TextInput
              required={props.required && props.required.has("street_number")}
              w={'25%'}
              key={form.key('addressNumber')}
              {...form.getInputProps('addressNumber')}
              label="Number" />
          </Group>

        </Stack>


        {props.buttons}

      </Stack>

    </form>

  )
}
