import '@testing-library/jest-dom'
import { renderLight, screen, renderDark } from '@/test-utils';
import { SharedClaims } from './SharedData';
import { Client } from '../types';


jest.mock("next/navigation", () => ({
    useRouter() {
        return {
            prefetch: () => null
        };
    },
    useSearchParams() {
        return {
            get: () => null
        };
    }
}));

describe('ConsentHeader renders', () => {

    it('renders correctly', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        const { container } = renderLight(
            <SharedClaims id={"1"} scopes={fakeClientClaims} onRevokeAll={async () => {}}/>)
        expect(container).toMatchSnapshot()
    });

    it('has title', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };
        renderLight(<SharedClaims id={"1"} scopes={fakeClientClaims} onRevokeAll={async () => {}}/>)
        
        const icon = screen.getByText("Shared profile details");
        expect(icon).toBeVisible();
    });


    it('has description', () => {

        const fakeClientClaims = {
        name: {id: 1, purpose: "need name", optional: true},
          photo: {id: 2, purpose: "need photo", optional: true},
          gender: {id: 3, purpose: "need gender", optional: true},
          occupation: {id: 4, purpose: "need occupation", optional: true},
          phone: {id: 5, purpose: "need phone", optional: true},
          company: {id: 6, purpose: "need company", optional: true},
          surname: {id: 7, purpose: "need surname", optional: true},
          email: {id: 8, purpose: "need email", optional: true},
          username: {id: 9, purpose: "need username", optional: true},
          date_of_birth: {id: 10, purpose: "need date_of_birth", optional: true},
          address:{id: 11, purpose: "need address", optional: true},
          title: {id: 12, purpose: "need title", optional: true},
        };

        renderLight(<SharedClaims id={"1"} scopes={fakeClientClaims} onRevokeAll={async () => {}}/>)
        
        const logo = screen.getByText("Choose what to revoke or purge all.");
        expect(logo).toBeVisible();
    });

})