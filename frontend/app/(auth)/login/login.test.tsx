import '@testing-library/jest-dom'
import { cleanSearchParams } from './utils';
import LoginForm from "./page";
import { renderLight } from '@/test-utils';

describe('cleanSearchParams function', () => {
  it('cleans', () => {
    const params = new URLSearchParams();
    params.append("a", "b");
    params.append("callbackUrl", "test");
    params.append("login_required", "true");
    params.append("token", "abc");
    const result = cleanSearchParams(params.toString());
    expect(result).toMatch("a=b")
  })
})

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


it('renders correctly', () => {
  const { container } = renderLight(<LoginForm />)
  expect(container).toMatchSnapshot()
});

