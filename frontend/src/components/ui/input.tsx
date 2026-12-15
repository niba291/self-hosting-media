import { cn } from '@/utils/cn';
import { Platform, TextInput } from 'react-native';
 
function Input({ className, ...props }: React.ComponentProps<typeof TextInput> & React.RefAttributes<TextInput>) {
  return (
    <TextInput
      className={cn(
        'bg-white text-neutral-900 flex h-10 w-full min-w-0 flex-row items-center rounded-md border border-neutral-300 px-3 py-1 text-base leading-5 shadow-sm shadow-black/5 sm:h-9 dark:border-neutral-700 dark:bg-neutral-900 dark:text-neutral-100',
        props.editable === false &&
        cn(
          'opacity-50',
          Platform.select({ web: 'disabled:pointer-events-none disabled:cursor-not-allowed' })
        ),
        Platform.select({
          web: cn(
            'placeholder:text-neutral-400 selection:bg-blue-600 selection:text-white outline-none transition-[color,box-shadow] md:text-sm dark:placeholder:text-neutral-500',
            'focus-visible:border-blue-500 focus-visible:ring-blue-500/50 focus-visible:ring-[3px]',
            'aria-invalid:ring-red-500/20 dark:aria-invalid:ring-red-500/40 aria-invalid:border-red-500'
          ),
          native: 'placeholder:text-neutral-400',
        }),
        className
      )}
      {...props}
    />
  );
}
 
export { Input };
