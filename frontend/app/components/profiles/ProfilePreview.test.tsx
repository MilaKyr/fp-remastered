import '@testing-library/jest-dom'
import { renderLight, renderDark, screen, act, } from '../../../test-utils';
import { ProfilePreview } from "./ProfilePreview";
import { Button } from '@mantine/core';

describe('ProfilePreview component', () => {

    it('renders correctly', () => {
        const { container } = renderLight(
            <ProfilePreview id='1' category="General" buttons={
                <Button>Click me</Button>
            } />)
        expect(container).toMatchSnapshot()
    });


    it('has button', () => {
        renderLight(<ProfilePreview id='1' category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("Click me")
        expect(btn).toBeVisible()
    });

     it('has photo', () => {
        renderLight(<ProfilePreview id='1' photo="poto" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByAltText("Avatar")
        expect(btn).toBeVisible()
    });

    it('has name', () => {
        renderLight(<ProfilePreview id='1' name="name" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("name")
        expect(btn).toBeVisible()
    });

    it('has name and surname', () => {
        renderLight(<ProfilePreview id='1' name="name" surname="surname" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("name surname")
        expect(btn).toBeVisible()
    });

    it('has username', () => {
        renderLight(<ProfilePreview id='1' username="username" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("username")
        expect(btn).toBeVisible()
    });

    it('has email', () => {
        renderLight(<ProfilePreview id='1' email="email" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("email")
        expect(btn).toBeVisible()
    });


    it('has name icon', () => {
        renderLight(<ProfilePreview id='1' name="name" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon user")
        expect(icon).toBeVisible()
    });


    it('has username icon', () => {
        renderLight(<ProfilePreview id='1' username="username" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon username")
        expect(icon).toBeVisible()
    });

    it('has email icon', () => {
        renderLight(<ProfilePreview id='1' email="email" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon email")
        expect(icon).toBeVisible()
    });

    it('has phone', () => {
        renderLight(<ProfilePreview id='1' phone="phone" category="General" buttons={<Button>Click me</Button>} />)
        const btn = screen.getByText("phone")
        expect(btn).toBeVisible()
    });

    it('has phone icon', () => {
        renderLight(<ProfilePreview id='1' phone="phone" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon phone")
        expect(icon).toBeVisible()
    });

    it('has Icon date of birth', () => {
        renderLight(<ProfilePreview id='1' dateOfBirth="dob" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon date of birth")
        expect(icon).toBeVisible()
    });

    it('has date of birth', () => {
        renderLight(<ProfilePreview id='1' dateOfBirth="2026/01/01" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByText("01.01.2026")
        expect(icon).toBeVisible()
    });

    it('has Icon occupation', () => {
        renderLight(<ProfilePreview id='1' occupation="occupation" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon occupation")
        expect(icon).toBeVisible()
    });

    it('has occupation', () => {
        renderLight(<ProfilePreview id='1' occupation="occupation" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByText("occupation")
        expect(icon).toBeVisible()
    });


    it('has company icon', () => {
        renderLight(<ProfilePreview id='1' company="company" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon company")
        expect(icon).toBeVisible()
    });

     it('has company', () => {
        renderLight(<ProfilePreview id='1' company="company" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByText("company")
        expect(icon).toBeVisible()
    });

    it('has info icon', () => {
        renderLight(<ProfilePreview id='1' company="company" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByLabelText("Icon importan info");
        expect(icon).toBeVisible()
    });


    it('has edit btn', () => {
        renderLight(<ProfilePreview id='1' company="company" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByText("Edit");
        expect(icon).toBeVisible()
    });

    it('has shared info', () => {
        renderLight(<ProfilePreview id='1' company="company" category="General" buttons={<Button>Click me</Button>} />)
        const icon = screen.getByText("You don't share this profile yet");
        expect(icon).toBeVisible()
    });
    
    
})
