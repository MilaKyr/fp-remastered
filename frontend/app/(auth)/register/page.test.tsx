import '@testing-library/jest-dom'
import RegistrationForm from "./page";
import { renderLight } from '@/test-utils';
import { checkBreach, existsInBreach, getPasswordHash, getPwned } from './utils';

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


global.fetch = jest.fn(() =>
  Promise.resolve({
    text: () => Promise.resolve( "a\nb\nc\nd\ne" ),
  }),
) as jest.Mock;

it('renders correctly', () => {
  const { container } = renderLight(<RegistrationForm />)
  expect(container).toMatchSnapshot()
});


describe('Breach functions', () => {
  it('properly looks for item in a list', () => {
     const exists = existsInBreach("a", ["a", "b", "c" , "d"]);
    expect(exists)
  })

  it('tranforms white-space separated list into array', () => {
     const results = getPwned("a");
     expect(fetch).toHaveBeenCalledTimes(1); 
    expect(results).resolves.toEqual(["a", "b", "c", "d", "e"])
  })

  it('hashes password', () => {
    const {prefix, suffix} = getPasswordHash("password");
    expect(prefix).toMatch("5baa6");
    expect(suffix).toMatch("1e4c9b93f3f0682250b6cf8331b7ee68fd8")
  })

})

