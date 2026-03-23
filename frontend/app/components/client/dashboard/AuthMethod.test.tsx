import '@testing-library/jest-dom'
import { AuthMethod } from './AuthMethod';
import { renderLight, renderDark, screen, act, fireEvent } from '@/test-utils';
import { getMoreSecureMethod, getSecurityValue } from './utils';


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


describe('AuthMethod renders', () => {
    it('renders secret basic correctly', () => {
        const { container } = renderLight(<AuthMethod authMethod='Secret Basic' />)
        expect(container).toMatchSnapshot()
    });

    it('renders secret post correctly', () => {
        const { container } = renderLight(<AuthMethod authMethod='Secret POST' />)
        expect(container).toMatchSnapshot()
    });

    it('renders secret JWT correctly', () => {
        const { container } = renderLight(<AuthMethod authMethod='Secret JWT' />)
        expect(container).toMatchSnapshot()
    });

    it('renders private JWT correctly', () => {
        const { container } = renderLight(<AuthMethod authMethod='Private JWT' />)
        expect(container).toMatchSnapshot()
    });

    it('has title visible', () => {
        renderLight(<AuthMethod authMethod='Private JWT' />);
        const btn = screen.getByText('Your Open ID Connect authorisation method');
        expect(btn).toBeVisible()
    });

    it('has authorisatiob basic information visible', () => {
        renderLight(<AuthMethod authMethod='Secret Basic' />);
        const msg = screen.getByText('The "Authorization" header must be present in your requests.');
        expect(msg).toBeVisible()
    });

     it('has authorisation post information visible', () => {
        renderLight(<AuthMethod authMethod='Secret POST' />);
        const msg = screen.getByText('Your ID and secret must be included in the body of the request');
        expect(msg).toBeVisible()
    });

     it('has authorisation private JWT information visible', () => {
        renderLight(<AuthMethod authMethod='Private JWT' />);
        const msg = screen.getByText('You must create a Json Web Token (JWT) and sign it using your private key with RS256 algorithm.');
        expect(msg).toBeVisible()
    });

     it('has authorisation secret JWT information visible', () => {
        renderLight(<AuthMethod authMethod='Secret JWT' />);
        const msg = screen.getByText('You must create a Json Web Token (JWT) and sign it using your secret with HMAC SHA-256 algorithm.');
        expect(msg).toBeVisible()
    });

    it('has correct risk value for secret JWT', () => {
        const value = getSecurityValue('Secret JWT');
        expect(value).toEqual(3)
    });

    it('has correct risk value for secret basic', () => {
        const value = getSecurityValue('Secret Basic');
        expect(value).toEqual(1)
    });

    it('has correct risk value for secret post', () => {
        const value = getSecurityValue('Secret POST');
        expect(value).toEqual(2)
    });

    it('has correct risk value for private JWT', () => {
        const value = getSecurityValue('Private JWT');
        expect(value).toEqual(4)
    });


     it('has correct risk description for secret JWT', () => {
        const value = getMoreSecureMethod('Secret JWT');
        expect(value).toEqual("More secure methods are: Private JWT")
    });

    it('has correct risk description for secret basic', () => {
        const value = getMoreSecureMethod('Secret Basic');
        expect(value).toEqual("More secure methods are: Secret POST, Secret JWT, Private JWT")
    });

    it('has correct risk description for secret post', () => {
        const value = getMoreSecureMethod('Secret POST');
        expect(value).toEqual("More secure methods are: Secret JWT, Private JWT")
    });

    it('has correct risk description for private JWT', () => {
        const value = getMoreSecureMethod('Private JWT');
        expect(value).toEqual("This is the most secure method")
    });
})